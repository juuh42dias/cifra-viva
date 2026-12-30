//! Captura do microfone com cpal (CoreAudio no macOS).
//!
//! O stream do CoreAudio é criado e mantido em uma thread própria. Assim, uma
//! enumeração ou abertura lenta do CoreAudio nunca congela a interface, e o
//! `cpal::Stream` (que não é `Send` no macOS) nunca cruza threads.

use std::fmt;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig};

/// Quantidade de amostras mono enviadas por bloco ao analisador.
const CHUNK_SAMPLES: usize = 1024;

#[derive(Debug, Clone)]
pub enum AudioError {
    NoInputDevices,
    DeviceNotFound(String),
    UnsupportedFormat(String),
    Backend(String),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AudioError::NoInputDevices => write!(
                f,
                "Nenhum microfone de entrada foi encontrado. Conecte um microfone e permita o acesso em Ajustes do Sistema › Privacidade e Segurança › Microfone."
            ),
            AudioError::DeviceNotFound(name) => write!(
                f,
                "O microfone \"{name}\" não está mais disponível. Escolha outro dispositivo de entrada."
            ),
            AudioError::UnsupportedFormat(fmt) => write!(
                f,
                "O microfone usa um formato de áudio não suportado ({fmt}). Escolha outro dispositivo."
            ),
            AudioError::Backend(msg) => write!(
                f,
                "Não foi possível abrir o microfone: {msg}. Se o macOS pedir permissão, permita o acesso em Ajustes do Sistema › Privacidade e Segurança › Microfone."
            ),
        }
    }
}

impl std::error::Error for AudioError {}

/// Dados do microfone aberto.
#[derive(Clone, Debug)]
pub struct MicInfo {
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: u16,
}

/// Eventos assíncronos da thread de áudio.
#[derive(Debug)]
pub enum AudioBackendEvent {
    /// Stream aberto e tocando; o analisador já pode consumir os blocos.
    Ready(MicInfo),
    /// Não foi possível abrir o microfone.
    Failed(AudioError),
    /// Erro durante a captura (ex.: permissão revogada, dispositivo removido).
    RuntimeError(String),
}

/// Backend de captura em execução (ou abrindo). Soltar este valor pede a
/// parada da thread de áudio e do stream.
pub struct AudioBackend {
    pub events: Receiver<AudioBackendEvent>,
    chunks: Option<Receiver<Vec<f32>>>,
    shutdown: mpsc::Sender<()>,
}

impl AudioBackend {
    /// Retira o canal de blocos de áudio (consumido uma única vez pelo analisador).
    pub fn take_chunks(&mut self) -> Option<Receiver<Vec<f32>>> {
        self.chunks.take()
    }
}

impl Drop for AudioBackend {
    fn drop(&mut self) {
        let _ = self.shutdown.send(());
    }
}

/// Lista os nomes dos dispositivos de entrada, com o padrão do sistema primeiro.
///
/// Pode demorar (o CoreAudio inspeciona cada dispositivo); chame em segundo plano.
pub fn list_input_devices() -> Vec<String> {
    let host = cpal::default_host();
    let mut names: Vec<String> = Vec::new();
    if let Ok(devices) = host.input_devices() {
        for device in devices {
            if let Ok(name) = device.name() {
                if !name.trim().is_empty() && !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    if let Some(default_name) = host.default_input_device().and_then(|d| d.name().ok()) {
        if let Some(pos) = names.iter().position(|n| n == &default_name) {
            names.remove(pos);
        }
        names.insert(0, default_name);
    }
    names
}

/// Inicia uma thread que abre o microfone e mantém o stream vivo até receber
/// o pedido de parada. O resultado da abertura chega em `AudioBackend::events`.
pub fn spawn_input(device_name: Option<String>) -> AudioBackend {
    let (chunk_tx, chunk_rx) = mpsc::sync_channel::<Vec<f32>>(64);
    let (event_tx, event_rx) = mpsc::channel::<AudioBackendEvent>();
    let (shutdown_tx, shutdown_rx) = mpsc::channel::<()>();
    let err_slot: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let err_slot_bg = Arc::clone(&err_slot);

    let _ = thread::Builder::new()
        .name("cifra-viva-coreaudio".to_string())
        .spawn(move || {
            match open_input_stream(device_name.as_deref(), chunk_tx, Arc::clone(&err_slot_bg)) {
                Ok((stream, info)) => {
                    if event_tx.send(AudioBackendEvent::Ready(info)).is_err() {
                        drop(stream);
                        return;
                    }
                    loop {
                        match shutdown_rx.recv_timeout(Duration::from_millis(80)) {
                            Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                            Err(RecvTimeoutError::Timeout) => {
                                let error =
                                    err_slot_bg.lock().ok().and_then(|mut slot| slot.take());
                                if let Some(raw) = error {
                                    let _ = event_tx.send(AudioBackendEvent::RuntimeError(raw));
                                    break;
                                }
                            }
                        }
                    }
                    // O stream é destruído aqui, fora da thread da interface.
                    drop(stream);
                }
                Err(err) => {
                    let _ = event_tx.send(AudioBackendEvent::Failed(err));
                }
            }
        });

    AudioBackend {
        events: event_rx,
        chunks: Some(chunk_rx),
        shutdown: shutdown_tx,
    }
}

fn open_input_stream(
    device_name: Option<&str>,
    chunk_tx: SyncSender<Vec<f32>>,
    error_slot: Arc<Mutex<Option<String>>>,
) -> Result<(Stream, MicInfo), AudioError> {
    let host = cpal::default_host();
    let device = match device_name {
        Some(wanted) => {
            // Caminho rápido: se o nome pedido é o microfone padrão do sistema,
            // usa-o diretamente sem reenumerar todos os dispositivos.
            let default = host.default_input_device();
            let default_matches = default
                .as_ref()
                .and_then(|d| d.name().ok())
                .is_some_and(|name| name == wanted);
            if default_matches {
                default.expect("default verificado acima")
            } else {
                let mut found = None;
                if let Ok(devices) = host.input_devices() {
                    for device in devices {
                        if device.name().ok().as_deref() == Some(wanted) {
                            found = Some(device);
                            break;
                        }
                    }
                }
                found.ok_or_else(|| AudioError::DeviceNotFound(wanted.to_string()))?
            }
        }
        None => host
            .default_input_device()
            .ok_or(AudioError::NoInputDevices)?,
    };

    let resolved_name = device.name().unwrap_or_else(|_| "Microfone".to_string());
    let supported = device
        .default_input_config()
        .map_err(|e| AudioError::Backend(e.to_string()))?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let sample_rate = config.sample_rate.0;
    let channels = config.channels;

    let stream = match sample_format {
        SampleFormat::F32 => build_input_stream::<f32>(&device, &config, chunk_tx, error_slot),
        SampleFormat::I16 => build_input_stream::<i16>(&device, &config, chunk_tx, error_slot),
        SampleFormat::U16 => build_input_stream::<u16>(&device, &config, chunk_tx, error_slot),
        other => Err(AudioError::UnsupportedFormat(format!("{other:?}"))),
    }?;

    stream
        .play()
        .map_err(|e| AudioError::Backend(e.to_string()))?;

    Ok((
        stream,
        MicInfo {
            device_name: resolved_name,
            sample_rate,
            channels,
        },
    ))
}

fn build_input_stream<T>(
    device: &cpal::Device,
    config: &StreamConfig,
    chunk_tx: SyncSender<Vec<f32>>,
    error_slot: Arc<Mutex<Option<String>>>,
) -> Result<Stream, AudioError>
where
    T: SizedSample + Send + 'static,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let mut pending: Vec<f32> = Vec::with_capacity(CHUNK_SAMPLES * 2);
    let err_slot = Arc::clone(&error_slot);
    device
        .build_input_stream(
            config,
            move |data: &[T], _info: &cpal::InputCallbackInfo| {
                if channels == 0 {
                    return;
                }
                for frame in data.chunks(channels) {
                    let mut sum = 0.0_f32;
                    for sample in frame {
                        sum += f32::from_sample(*sample);
                    }
                    pending.push(sum / channels as f32);
                    if pending.len() >= CHUNK_SAMPLES {
                        let block =
                            std::mem::replace(&mut pending, Vec::with_capacity(CHUNK_SAMPLES * 2));
                        match chunk_tx.try_send(block) {
                            Ok(())
                            | Err(TrySendError::Full(_))
                            | Err(TrySendError::Disconnected(_)) => {}
                        }
                    }
                }
            },
            move |err| {
                if let Ok(mut slot) = err_slot.lock() {
                    if slot.is_none() {
                        *slot = Some(err.to_string());
                    }
                }
            },
            None,
        )
        .map_err(|e| AudioError::Backend(e.to_string()))
}

/// Mensagem amigável para erros assíncronos do stream (ex.: permissão revogada).
pub fn friendly_stream_error(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if lower.contains("permission")
        || lower.contains("denied")
        || lower.contains("not permitted")
        || lower.contains("access")
        || lower.contains("insufficient")
    {
        "O macOS interrompeu o acesso ao microfone. Abra Ajustes do Sistema › Privacidade e Segurança › Microfone e permita o Cifra Viva (ou o Terminal, se estiver rodando por cargo run).".to_string()
    } else if lower.contains("device") && (lower.contains("not") || lower.contains("unavailable")) {
        "O microfone foi desconectado. Escolha outro dispositivo e inicie a escuta de novo."
            .to_string()
    } else {
        format!("A captura de áudio foi interrompida: {raw}")
    }
}
