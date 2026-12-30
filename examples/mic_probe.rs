//! Diagnóstico de microfone: lista dispositivos, abre o padrão e mede o sinal.
//!
//! Uso: cargo run --example mic_probe -- [segundos]

use std::sync::mpsc;
use std::time::{Duration, Instant};

use cifra_viva::audio::{spawn_input, AudioBackendEvent};

fn main() {
    let secs: f32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(4.0);
    if std::env::args().any(|a| a == "--list") {
        eprintln!("listando dispositivos...");
        let t = Instant::now();
        let devices = cifra_viva::audio::list_input_devices();
        eprintln!(
            "{:?} dispositivos em {:.1}s",
            devices,
            t.elapsed().as_secs_f32()
        );
    }

    let mut backend = spawn_input(None);
    let chunks = backend.take_chunks().expect("canal de blocos");
    let start = Instant::now();
    let mut ready = false;
    let mut blocks = 0usize;
    let mut peak = 0.0_f32;
    let mut sum_sq = 0.0_f64;
    let mut samples = 0usize;
    loop {
        match backend.events.try_recv() {
            Ok(AudioBackendEvent::Ready(info)) => {
                eprintln!(
                    "microfone aberto: {} @ {} Hz, {} canal(is)",
                    info.device_name, info.sample_rate, info.channels
                );
                ready = true;
            }
            Ok(AudioBackendEvent::Failed(e)) => {
                eprintln!("falha ao abrir: {e}");
                return;
            }
            Ok(AudioBackendEvent::RuntimeError(e)) => {
                eprintln!("erro em execução: {e}");
                return;
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => break,
        }
        while let Ok(block) = chunks.try_recv() {
            blocks += 1;
            for s in &block {
                peak = peak.max(s.abs());
                sum_sq += (*s as f64) * (*s as f64);
                samples += 1;
            }
        }
        if start.elapsed() >= Duration::from_secs_f32(secs) {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    eprintln!(
        "pronto={ready} blocos={blocks} amostras={samples} pico={peak:.3} rms={:.4}",
        if samples > 0 {
            (sum_sq / samples as f64).sqrt()
        } else {
            0.0
        }
    );
    if !ready {
        eprintln!(
            "O microfone não abriu em {:.0}s. Verifique a permissão em Ajustes do Sistema › Privacidade e Segurança › Microfone ou se outro app está usando o dispositivo.",
            secs
        );
    }
}
