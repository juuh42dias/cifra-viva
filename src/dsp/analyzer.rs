//! Linha de montagem em segundo plano: blocos de áudio -> quadros -> eventos.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::thread;
use std::time::Duration;

use super::chroma::ChromaAnalyzer;
use super::pitch::{detect_pitch, PitchEstimate};
use super::segmenter::{ChordSegmenter, SegmenterOutput};
use crate::music::chord::{Chord, ChordMatch, Chroma};

#[derive(Clone, Debug, Default)]
pub struct RecognizedTrack {
    pub artist: String,
    pub title: String,
    pub album: Option<String>,
}

#[derive(Clone, Debug)]
pub struct FrameAnalysis {
    /// Tempo monotônico desde o início da captura, em milissegundos.
    pub at_ms: u64,
    pub chroma: Chroma,
    pub bass: Option<u8>,
    pub rms: f32,
    pub db: f32,
    pub silent: bool,
    pub pitch: Option<PitchEstimate>,
    pub current_chord: Option<Chord>,
    pub current_confidence: f32,
    pub new_stable_chord: Option<Chord>,
    pub pending_chord: Option<Chord>,
    /// Melhor acorde no quadro bruto (sem suavização temporal).
    pub raw_chord: Option<Chord>,
    pub raw_confidence: f32,
    /// Similaridade bruta do melhor modelo de acorde no quadro.
    pub match_score: f32,
}

#[derive(Clone, Debug)]
pub enum AnalyzerEvent {
    Frame(FrameAnalysis),
    IdentifyProgress { elapsed_s: f32, total_s: f32 },
    IdentifyFinished(Result<RecognizedTrack, String>),
}

#[derive(Clone, Debug)]
pub enum ControlMsg {
    StartIdentify { seconds: f32 },
    Shutdown,
}

/// Inicia a thread de análise. Ela termina quando o canal de áudio fecha ou
/// quando recebe `ControlMsg::Shutdown`.
pub fn spawn_analyzer(
    sample_rate: u32,
    chunks: Receiver<Vec<f32>>,
    controls: Receiver<ControlMsg>,
    events: Sender<AnalyzerEvent>,
) -> thread::JoinHandle<()> {
    thread::Builder::new()
        .name("cifra-viva-analyser".to_string())
        .spawn(move || analyzer_loop(sample_rate, chunks, controls, events))
        .expect("falha ao criar a thread de análise")
}

struct IdentifyState {
    total_s: f32,
    raw: Vec<f32>,
    last_elapsed_report: f32,
}

fn analyzer_loop(
    sample_rate: u32,
    chunks: Receiver<Vec<f32>>,
    controls: Receiver<ControlMsg>,
    events: Sender<AnalyzerEvent>,
) {
    let sr = sample_rate.max(8_000);
    let sr_usize = sr as usize;
    let mut chroma_analyzer = ChromaAnalyzer::new(sr);
    let fft_size = chroma_analyzer.fft_size();
    let pitch_window = if sr >= 88_000 { 8192 } else { 4096 };
    let needed = fft_size.max(pitch_window);
    let hop = if sr >= 88_000 { 4096 } else { 2048 };
    let mut segmenter = ChordSegmenter::default_settings();
    let mut ring: VecDeque<f32> = VecDeque::with_capacity(needed + 4096);
    let mut since_last_frame = 0usize;
    let mut total_samples: u64 = 0;
    let mut identify: Option<IdentifyState> = None;
    let mut closed = false;
    // Suavização temporal do cromagrama e votação do baixo: essencial para
    // música gravada, onde bateria, voz e instrumentos oscilam quadro a quadro.
    let mut smoothed_chroma: Chroma = [0.0; 12];
    let mut smoothed_bass_votes: [f32; 12] = [0.0; 12];
    let mut have_smoothed = false;

    while !closed {
        // Controle vindo da interface.
        loop {
            match controls.try_recv() {
                Ok(ControlMsg::StartIdentify { seconds }) => {
                    if identify.is_none() {
                        let total_s = seconds.clamp(3.0, 12.0);
                        identify = Some(IdentifyState {
                            total_s,
                            raw: Vec::new(),
                            last_elapsed_report: -1.0,
                        });
                        let _ = events.send(AnalyzerEvent::IdentifyProgress {
                            elapsed_s: 0.0,
                            total_s,
                        });
                    }
                }
                Ok(ControlMsg::Shutdown) => {
                    closed = true;
                    break;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    closed = true;
                    break;
                }
            }
        }
        if closed {
            break;
        }

        // Áudio vindo do callback do microfone.
        match chunks.recv_timeout(Duration::from_millis(25)) {
            Ok(chunk) => {
                if chunk.is_empty() {
                    continue;
                }
                total_samples += chunk.len() as u64;
                if let Some(state) = identify.as_mut() {
                    state.raw.extend_from_slice(&chunk);
                }
                ring.extend(chunk.iter().copied());
                since_last_frame += chunk.len();
                if ring.len() > needed + hop {
                    let excess = ring.len() - needed;
                    ring.drain(..excess);
                }
                while ring.len() >= needed && since_last_frame >= hop {
                    since_last_frame = 0;
                    let at_ms = total_samples * 1000 / sr_usize as u64;
                    let window: Vec<f32> = ring.iter().copied().collect();
                    let chroma_slice = &window[window.len() - fft_size..];
                    let spectral = chroma_analyzer.analyze(chroma_slice);
                    let raw_match: Option<ChordMatch> = spectral.chord_match();

                    // Atualiza cromagrama suave e votos de baixo.
                    if spectral.silent {
                        for (value, votes) in smoothed_chroma
                            .iter_mut()
                            .zip(smoothed_bass_votes.iter_mut())
                        {
                            *value *= 0.80;
                            *votes *= 0.80;
                        }
                        let peak = smoothed_chroma.iter().cloned().fold(0.0_f32, f32::max);
                        if peak < 0.04 {
                            have_smoothed = false;
                        }
                    } else {
                        if !have_smoothed {
                            smoothed_chroma = spectral.chroma;
                            smoothed_bass_votes = [0.0; 12];
                            have_smoothed = true;
                        } else {
                            for (smooth, raw) in
                                smoothed_chroma.iter_mut().zip(spectral.chroma.iter())
                            {
                                *smooth = 0.68 * *smooth + 0.32 * *raw;
                            }
                        }
                        for votes in smoothed_bass_votes.iter_mut() {
                            *votes *= 0.82;
                        }
                        if let Some(pc) = spectral.bass {
                            smoothed_bass_votes[pc as usize] += 1.0;
                        }
                    }
                    let smooth_peak = smoothed_chroma.iter().cloned().fold(0.0_f32, f32::max);
                    if smooth_peak > 1e-6 {
                        for value in smoothed_chroma.iter_mut() {
                            *value = (*value / smooth_peak).clamp(0.0, 1.0);
                        }
                    }
                    let (bass_pc, bass_best) = smoothed_bass_votes
                        .iter()
                        .enumerate()
                        .max_by(|a, b| a.1.total_cmp(b.1))
                        .map(|(i, v)| (i as u8, *v))
                        .unwrap_or((0, 0.0));
                    let smoothed_bass = if bass_best >= 0.9 {
                        Some(bass_pc)
                    } else {
                        None
                    };
                    let smooth_frame = super::chroma::SpectralFrame {
                        chroma: smoothed_chroma,
                        bass: smoothed_bass,
                        rms: spectral.rms,
                        db: spectral.db,
                        silent: spectral.silent,
                    };
                    let matched: Option<ChordMatch> = smooth_frame.chord_match();
                    let seg: SegmenterOutput = segmenter.process(at_ms, &smooth_frame, &matched);
                    let pitch_slice = &window[window.len() - pitch_window.min(window.len())..];
                    let pitch: Option<PitchEstimate> = detect_pitch(pitch_slice, sr, 55.0, 1_200.0);

                    let frame = FrameAnalysis {
                        at_ms,
                        chroma: smoothed_chroma,
                        bass: smoothed_bass,
                        rms: spectral.rms,
                        db: spectral.db,
                        silent: spectral.silent,
                        pitch,
                        current_chord: seg.current_chord,
                        current_confidence: seg.current_confidence,
                        new_stable_chord: seg.new_stable_chord,
                        pending_chord: seg.pending_chord,
                        raw_chord: raw_match.as_ref().map(|m| m.chord),
                        raw_confidence: raw_match.as_ref().map(|m| m.confidence).unwrap_or(0.0),
                        match_score: matched.as_ref().map(|m| m.score).unwrap_or(0.0),
                    };
                    if events.send(AnalyzerEvent::Frame(frame)).is_err() {
                        return;
                    }
                }

                // Captura para identificação: coleta e, ao completar, reconhece em outra thread.
                let finished = identify
                    .as_ref()
                    .is_some_and(|s| s.raw.len() as f32 >= s.total_s * sr as f32);
                if finished {
                    let state = identify.take().expect("identify state");
                    let pcm16 = resample_to_16k_i16(&state.raw, sr);
                    let total_s = state.total_s;
                    let events_clone = events.clone();
                    thread::Builder::new()
                        .name("cifra-viva-recognize".to_string())
                        .spawn(move || {
                            let result = recognize_samples(&pcm16);
                            let _ = events_clone.send(AnalyzerEvent::IdentifyProgress {
                                elapsed_s: total_s,
                                total_s,
                            });
                            let _ = events_clone.send(AnalyzerEvent::IdentifyFinished(result));
                        })
                        .ok();
                } else if let Some(state) = identify.as_mut() {
                    let elapsed = (state.raw.len() as f32 / sr as f32).min(state.total_s);
                    if elapsed - state.last_elapsed_report >= 0.12 {
                        state.last_elapsed_report = elapsed;
                        let _ = events.send(AnalyzerEvent::IdentifyProgress {
                            elapsed_s: elapsed,
                            total_s: state.total_s,
                        });
                    }
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
}

/// Reamostragem linear para 16 kHz mono e conversão para PCM 16 bits.
/// É o formato esperado pelo reconhecedor de impressão digital.
pub fn resample_to_16k_i16(input: &[f32], input_rate: u32) -> Vec<i16> {
    const TARGET: u32 = 16_000;
    if input.is_empty() || input_rate == 0 {
        return Vec::new();
    }
    if input_rate == TARGET {
        return input
            .iter()
            .map(|s| (s.clamp(-1.0, 1.0) * 32_767.0).round() as i16)
            .collect();
    }
    let out_len = ((input.len() as u64 * TARGET as u64) / input_rate as u64) as usize;
    let step = input_rate as f64 / TARGET as f64;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * step;
        let idx = pos.floor() as usize;
        let frac = (pos - idx as f64) as f32;
        let a = input.get(idx).copied().unwrap_or(0.0);
        let b = input.get(idx + 1).copied().unwrap_or(a);
        let sample = a + (b - a) * frac;
        out.push((sample.clamp(-1.0, 1.0) * 32_767.0).round() as i16);
    }
    out
}

#[cfg(feature = "recognize")]
fn recognize_samples(pcm16: &[i16]) -> Result<RecognizedTrack, String> {
    use songrec::{Config, SongRec};
    let engine = SongRec::new(
        Config::default()
            .with_quiet_mode(true)
            .with_network_timeout(15),
    );
    match engine.recognize_from_samples(pcm16, 16_000) {
        Ok(result) => Ok(RecognizedTrack {
            artist: result.artist_name.trim().to_string(),
            title: result.song_name.trim().to_string(),
            album: result.album_name,
        }),
        Err(err) => {
            let text = err.to_string();
            let lower = text.to_lowercase();
            if lower.contains("no track")
                || lower.contains("no matches")
                || lower.contains("no match")
            {
                Err("Não consegui reconhecer esta música. Aproxime a caixa de som, aumente um pouco o volume e tente de novo — ou busque pelo nome.".to_string())
            } else {
                Err(format!(
                    "O reconhecimento não respondeu agora. Verifique a internet e tente de novo. ({text})"
                ))
            }
        }
    }
}

#[cfg(not(feature = "recognize"))]
fn recognize_samples(_pcm16: &[i16]) -> Result<RecognizedTrack, String> {
    Err("Este binário foi compilado sem o recurso de reconhecimento por áudio. Use a busca pelo nome.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::chroma::{chord_midi_voicing, synthesize_chord};
    use crate::music::chord::Chord;
    use std::sync::mpsc;

    #[test]
    fn resamples_length_and_amplitude() {
        let rate = 48_000u32;
        let input: Vec<f32> = (0..rate)
            .map(|i| (std::f32::consts::TAU * 440.0 * i as f32 / rate as f32).sin() * 0.5)
            .collect();
        let pcm = resample_to_16k_i16(&input, rate);
        assert_eq!(pcm.len(), 16_000);
        let peak = pcm.iter().map(|s| s.abs()).max().unwrap();
        assert!((peak as i32 - 16_384).abs() < 300, "pico {peak}");
    }

    #[test]
    fn end_to_end_analyzer_detects_progression() {
        let sr = 44_100u32;
        let (chunk_tx, chunk_rx) = mpsc::channel::<Vec<f32>>();
        let (ctrl_tx, ctrl_rx) = mpsc::channel::<ControlMsg>();
        let (event_tx, event_rx) = mpsc::channel::<AnalyzerEvent>();
        let handle = spawn_analyzer(sr, chunk_rx, ctrl_rx, event_tx);

        // 1,1 s de Sol maior seguido de 1,1 s de Ré maior, em blocos de 1024.
        let progression = [
            Chord::from_symbol("G").unwrap(),
            Chord::from_symbol("D").unwrap(),
        ];
        let mut audio: Vec<f32> = Vec::new();
        for chord in progression {
            let voicing = chord_midi_voicing(chord);
            let mut segment = synthesize_chord(&voicing, sr, 1.1);
            // Pequeno silêncio entre os acordes para não misturar quadros.
            segment.extend(std::iter::repeat_n(0.0, (0.15 * sr as f32) as usize));
            audio.extend(segment);
        }
        for chunk in audio.chunks(1024) {
            let _ = chunk_tx.send(chunk.to_vec());
        }
        drop(chunk_tx);

        let mut stable_sequence: Vec<Chord> = Vec::new();
        let mut frame_count = 0usize;
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while std::time::Instant::now() < deadline {
            match event_rx.recv_timeout(Duration::from_secs(3)) {
                Ok(AnalyzerEvent::Frame(frame)) => {
                    frame_count += 1;
                    if let Some(chord) = frame.new_stable_chord {
                        stable_sequence.push(chord);
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        let _ = ctrl_tx.send(ControlMsg::Shutdown);
        let _ = handle.join();
        assert!(frame_count > 10, "poucos quadros: {frame_count}");
        let symbols: Vec<String> = stable_sequence.iter().map(|c| c.symbol()).collect();
        assert_eq!(symbols, vec!["G".to_string(), "D".to_string()]);
    }
}
