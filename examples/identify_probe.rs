//! Diagnóstico de identificação de música: alimenta um WAV PCM 16 bits no
//! analisador, dispara a captura de 7 s e imprime o resultado do reconhecedor.
//!
//! Uso (precisa do recurso `recognize`, ligado por padrão):
//!   cargo run --example identify_probe -- caminho/audio.wav [segundos]
//!
//! Converta a entrada para WAV PCM 16 bits antes, por exemplo:
//!   afconvert -f WAVE -d LEI16@44100 -c 1 entrada.mp3 saida.wav

use std::env;
use std::fs;
use std::sync::mpsc;
use std::time::Duration;

use cifra_viva::dsp::analyzer::{spawn_analyzer, AnalyzerEvent, ControlMsg};

fn read_wav_pcm16(path: &str) -> Result<(Vec<i16>, u32, u16), String> {
    let bytes = fs::read(path).map_err(|e| format!("não foi possível ler {path}: {e}"))?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("arquivo não é um WAV RIFF".to_string());
    }
    let mut pos = 12usize;
    let mut channels = 1u16;
    let mut sample_rate = 44_100u32;
    let mut bits = 16u16;
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let body_start = pos + 8;
        let body_end = (body_start + size).min(bytes.len());
        if id == b"fmt " && size >= 16 {
            let fmt = &bytes[body_start..body_end];
            channels = u16::from_le_bytes([fmt[2], fmt[3]]);
            sample_rate = u32::from_le_bytes([fmt[4], fmt[5], fmt[6], fmt[7]]);
            bits = u16::from_le_bytes([fmt[14], fmt[15]]);
        } else if id == b"data" {
            data = Some(&bytes[body_start..body_end]);
        }
        pos = body_start + size + (size % 2);
    }
    if bits != 16 {
        return Err(format!(
            "apenas PCM 16 bits é suportado (recebido {bits} bits)"
        ));
    }
    let data = data.ok_or("chunk de dados ausente")?;
    let samples: Vec<i16> = data
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .collect();
    Ok((samples, sample_rate, channels))
}

fn main() {
    if !cfg!(feature = "recognize") {
        eprintln!("compile com o recurso padrão `recognize` (sem --no-default-features)");
        std::process::exit(2);
    }
    let path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("uso: cargo run --example identify_probe -- arquivo.wav [segundos]");
        std::process::exit(2);
    });
    let seconds: f32 = env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(7.0);
    let (interleaved, sample_rate, channels) = match read_wav_pcm16(&path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("erro: {e}");
            std::process::exit(1);
        }
    };
    let channels = channels.max(1) as usize;
    let mono: Vec<f32> = interleaved
        .chunks(channels)
        .map(|frame| frame.iter().map(|s| *s as f32 / 32768.0).sum::<f32>() / channels as f32)
        .collect();
    let needed = (sample_rate as f32 * seconds) as usize;
    if mono.len() < needed {
        eprintln!(
            "áudio curto: {:.1}s, preciso de {:.0}s",
            mono.len() as f32 / sample_rate as f32,
            seconds
        );
        std::process::exit(1);
    }
    let (chunk_tx, chunk_rx) = mpsc::channel::<Vec<f32>>();
    let (ctrl_tx, ctrl_rx) = mpsc::channel::<ControlMsg>();
    let (event_tx, event_rx) = mpsc::channel::<AnalyzerEvent>();
    let handle = spawn_analyzer(sample_rate, chunk_rx, ctrl_rx, event_tx);
    for chunk in mono[..needed].chunks(1024) {
        if chunk_tx.send(chunk.to_vec()).is_err() {
            break;
        }
    }
    let _ = ctrl_tx.send(ControlMsg::StartIdentify { seconds });
    println!(
        "enviados {:.1}s de áudio; aguardando reconhecimento...",
        seconds
    );
    let mut last_progress = -1.0_f32;
    loop {
        match event_rx.recv_timeout(Duration::from_secs(25)) {
            Ok(AnalyzerEvent::IdentifyProgress { elapsed_s, .. }) => {
                if elapsed_s - last_progress >= 1.0 || elapsed_s >= seconds {
                    last_progress = elapsed_s;
                    println!("  ouvindo... {:.1}s", elapsed_s);
                }
            }
            Ok(AnalyzerEvent::IdentifyFinished(result)) => {
                match result {
                    Ok(track) => println!(
                        "RECONHECIDO: {} — {} {:?}",
                        track.artist, track.title, track.album
                    ),
                    Err(message) => println!("NÃO RECONHECIDO: {message}"),
                }
                let _ = ctrl_tx.send(ControlMsg::Shutdown);
                drop(chunk_tx);
                let _ = handle.join();
                return;
            }
            Ok(AnalyzerEvent::Frame(_)) => {}
            Err(_) => {
                println!("tempo esgotado sem resposta do reconhecedor");
                let _ = ctrl_tx.send(ControlMsg::Shutdown);
                drop(chunk_tx);
                let _ = handle.join();
                return;
            }
        }
    }
}
