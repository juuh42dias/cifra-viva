//! Ferramenta de diagnóstico: roda o analisador em um WAV PCM 16 bits.
//!
//! Uso:
//!   cargo run --example analyze_wav -- caminho/para/audio.wav
//!
//! Converta qualquer música para WAV 44,1 kHz mono 16 bits antes:
//!   afconvert -f WAVE -d LEI16@44100 -c 1 entrada.mp3 saida.wav

use std::env;
use std::fs;
use std::sync::mpsc;
use std::time::{Duration, Instant};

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
    let path = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("uso: cargo run --example analyze_wav -- arquivo.wav");
        std::process::exit(2);
    });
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
    println!(
        "{}: {:.1}s, {} Hz, {} canal(is)",
        path,
        mono.len() as f32 / sample_rate as f32,
        sample_rate,
        channels
    );
    let (chunk_tx, chunk_rx) = mpsc::channel::<Vec<f32>>();
    let (_ctrl_tx, ctrl_rx) = mpsc::channel::<ControlMsg>();
    let (event_tx, event_rx) = mpsc::channel::<AnalyzerEvent>();
    let handle = spawn_analyzer(sample_rate, chunk_rx, ctrl_rx, event_tx);
    let audio = mono.clone();
    std::thread::spawn(move || {
        for chunk in audio.chunks(1024) {
            if chunk_tx.send(chunk.to_vec()).is_err() {
                break;
            }
        }
    });
    let mut last_print = Instant::now() - Duration::from_secs(1);
    let mut count = 0usize;
    let mut stable_count = 0usize;
    while let Ok(AnalyzerEvent::Frame(frame)) = event_rx.recv() {
        count += 1;
        if let Some(chord) = frame.new_stable_chord {
            stable_count += 1;
            println!(
                "{:6.2}s  ESTÁVEL  {:<5} confiança {:.0}%  (nota {:?})",
                frame.at_ms as f32 / 1000.0,
                chord.symbol(),
                frame.current_confidence * 100.0,
                frame.pitch.map(|p| p.nearest_midi)
            );
        } else if last_print.elapsed() >= Duration::from_millis(1000) {
            last_print = Instant::now();
            println!(
                "{:6.2}s  atual {:?} pend. {:?}  raw {:?} {:.2}  score {:.2}  baixo {:?}  nota {:?}",
                frame.at_ms as f32 / 1000.0,
                frame.current_chord.map(|c| c.symbol()),
                frame.pending_chord.map(|c| c.symbol()),
                frame.raw_chord.map(|c| c.symbol()),
                frame.raw_confidence,
                frame.match_score,
                frame.bass.map(cifra_viva::music::theory::pc_label),
                frame.pitch.map(|p| cifra_viva::music::theory::midi_note_name(p.nearest_midi))
            );
        }
    }
    let _ = handle.join();
    println!("quadros analisados: {count}, acordes estáveis: {stable_count}");
}
