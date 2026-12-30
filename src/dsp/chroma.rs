//! Cromagrama e estimativa de acordes por soma harmônica + modelos.

use std::sync::Arc;

use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};

use crate::music::chord::{match_chord, Chord, ChordMatch, Chroma};
use crate::music::theory::midi_to_freq;

const SILENCE_RMS: f32 = 0.0018;

#[derive(Clone, Debug)]
pub struct SpectralFrame {
    /// Cromagrama normalizado (0 a 1) por classe de altura.
    pub chroma: Chroma,
    /// Classe de altura mais grave percebida, quando confiável.
    pub bass: Option<u8>,
    pub rms: f32,
    pub db: f32,
    pub silent: bool,
}

impl SpectralFrame {
    pub fn silent() -> Self {
        Self {
            chroma: [0.0; 12],
            bass: None,
            rms: 0.0,
            db: -120.0,
            silent: true,
        }
    }

    pub fn chord_match(&self) -> Option<ChordMatch> {
        if self.silent {
            None
        } else {
            match_chord(&self.chroma, self.bass)
        }
    }
}

/// Analisador espectral com buffer e janela reaproveitados entre quadros.
pub struct ChromaAnalyzer {
    sample_rate: u32,
    fft_size: usize,
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    window_sum: f32,
    buffer: Vec<Complex32>,
    scratch: Vec<Complex32>,
    magnitudes: Vec<f32>,
}

impl ChromaAnalyzer {
    pub fn new(sample_rate: u32) -> Self {
        let sample_rate = sample_rate.max(8_000);
        // ~186 ms a 44,1/48 kHz: resolução de 5,4/5,9 Hz, suficiente para separar
        // fundamentais vizinhas do registro grave (ex.: Si3 246,9 Hz e Dó4 261,6 Hz).
        let fft_size = if sample_rate >= 88_200 {
            16384
        } else if sample_rate >= 32_000 {
            8192
        } else {
            4096
        };
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(fft_size);
        let window: Vec<f32> = (0..fft_size)
            .map(|i| 0.5 * (1.0 - (std::f32::consts::TAU * i as f32 / fft_size as f32).cos()))
            .collect();
        let window_sum = window.iter().sum::<f32>().max(1e-9);
        let scratch_len = fft.get_inplace_scratch_len();
        Self {
            sample_rate,
            fft_size,
            fft,
            window,
            window_sum,
            buffer: vec![Complex32::new(0.0, 0.0); fft_size],
            scratch: vec![Complex32::new(0.0, 0.0); scratch_len],
            magnitudes: vec![0.0; fft_size / 2 + 1],
        }
    }

    pub fn fft_size(&self) -> usize {
        self.fft_size
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Analisa um quadro de áudio (usa as amostras mais recentes se houver mais
    /// que `fft_size`; completa com zeros se houver menos).
    pub fn analyze(&mut self, samples: &[f32]) -> SpectralFrame {
        if samples.is_empty() {
            return SpectralFrame::silent();
        }
        let n = samples.len();
        let mean = samples.iter().sum::<f32>() / n as f32;
        let rms = (samples.iter().map(|s| s * s).sum::<f32>() / n as f32).sqrt();
        let db = 20.0 * rms.max(1e-6).log10();
        if rms < SILENCE_RMS {
            return SpectralFrame {
                chroma: [0.0; 12],
                bass: None,
                rms,
                db,
                silent: true,
            };
        }

        let take = n.min(self.fft_size);
        let offset = n - take;
        let pad = self.fft_size - take;
        for (i, slot) in self.buffer.iter_mut().enumerate() {
            let sample = if i < pad {
                0.0
            } else {
                (samples[offset + i - pad] - mean) * self.window[i]
            };
            *slot = Complex32::new(sample, 0.0);
        }
        let scratch = &mut self.scratch;
        self.fft.process_with_scratch(&mut self.buffer, scratch);

        let half = self.fft_size / 2;
        for (k, mag) in self.magnitudes.iter_mut().enumerate().take(half + 1) {
            let c = self.buffer[k];
            *mag = 2.0 * (c.re * c.re + c.im * c.im).sqrt() / self.window_sum;
        }

        // Cromagrama por picos espectrais: cada pico local entra na classe de
        // altura mais próxima, com compressão logarítmica da magnitude. Isso
        // evita a "soma harmônica ingênua", que transforma harmônicos de cada
        // nota em fundamentais fantasmas (quintas e terças paralelas).
        let sr = self.sample_rate as f32;
        let half = self.fft_size / 2;
        let bin_hz = sr / self.fft_size as f32;
        let k_lo = ((58.0 / bin_hz).floor() as usize).max(3);
        let k_hi = ((2_400.0 / bin_hz).ceil() as usize).min(half.saturating_sub(2));
        let mut chroma = [0.0_f32; 12];
        // (frequência, magnitude, classe de altura) dos picos graves.
        let mut low_bins: Vec<(f32, f32, u8)> = Vec::new();

        for k in k_lo..=k_hi {
            let m = self.magnitudes[k];
            if m < 0.00035 {
                continue;
            }
            // Pico local em uma vizinhança de ±2 bins.
            let is_peak = self.magnitudes[k - 1] <= m
                && self.magnitudes[k + 1] <= m
                && self.magnitudes[k - 2] <= m
                && self.magnitudes[k + 2] <= m
                && (self.magnitudes[k - 1] < m || self.magnitudes[k + 1] < m);
            if !is_peak {
                continue;
            }
            // Interpolação parabólica no log da magnitude para obter a
            // frequência abaixo da resolução de um bin. Sem isso, notas graves
            // (ex.: Ré3 a 146,8 Hz) caem a quase meio semitom do bin mais próximo.
            let (left, center, right) = (
                (self.magnitudes[k - 1] + 1e-9).ln(),
                (m + 1e-9).ln(),
                (self.magnitudes[k + 1] + 1e-9).ln(),
            );
            let denom = left - 2.0 * center + right;
            let delta = if denom.abs() > 1e-9 {
                (0.5 * (left - right) / denom).clamp(-0.5, 0.5)
            } else {
                0.0
            };
            let freq = (k as f32 + delta) * bin_hz;
            let midi = 69.0 + 12.0 * (freq / 440.0).log2();
            let nearest = midi.round();
            let dev = (midi - nearest).abs(); // em semitons, 0 a 0,5
            if dev > 0.38 {
                continue;
            }
            let pc = (nearest.rem_euclid(12.0)) as usize;
            // Compressão logarítmica + peso decrescente para agudos.
            let freq_weight = 1.0 / (1.0 + (freq / 1_500.0).powi(2)).sqrt();
            let tuning_weight = 1.0 - 0.30 * dev;
            let energy = (1.0 + 25.0 * m).ln() * freq_weight * tuning_weight;
            chroma[pc] += energy;
            // O baixo do violão/guitarra em afinação padrão está entre Mi2
            // (82 Hz) e Sol3 (196 Hz); a faixa abaixo inclui uma folga.
            if (60.0..=210.0).contains(&freq) {
                low_bins.push((freq, m, pc as u8));
            }
        }

        let max_pc = chroma.iter().cloned().fold(0.0_f32, f32::max);
        if max_pc < 0.02 {
            return SpectralFrame {
                chroma: [0.0; 12],
                bass: None,
                rms,
                db,
                silent: true,
            };
        }
        for v in &mut chroma {
            *v = (*v / max_pc).clamp(0.0, 1.0);
        }

        // Baixo percebido: a fundamental mais grave com energia relevante entre
        // ~60 Hz e ~210 Hz (Mi2 a Lá3). A nota mais grave soando é, na maioria
        // das posições de violão, a corda grave do acorde.
        let low_max = low_bins.iter().map(|(_, m, _)| *m).fold(0.0_f32, f32::max);
        let bass = if low_max >= 0.0045 {
            low_bins
                .iter()
                .filter(|(_, m, _)| *m >= 0.35 * low_max)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, _, pc)| *pc)
        } else {
            None
        };

        SpectralFrame {
            chroma,
            bass,
            rms,
            db,
            silent: false,
        }
    }
}

/// Melhor acorde para um quadro espectral.
pub fn chord_for_frame(
    analyzer: &mut ChromaAnalyzer,
    samples: &[f32],
) -> (SpectralFrame, Option<ChordMatch>) {
    let frame = analyzer.analyze(samples);
    let matched = frame.chord_match();
    (frame, matched)
}

// ---------------------------------------------------------------------------
// Síntese para testes e modo demonstração (não é usada na captura do microfone)
// ---------------------------------------------------------------------------

/// Gera um acorde sintético com notas e harmônicos, útil para testes e para o
/// modo de demonstração da interface.
pub fn synthesize_chord(midis: &[u8], sample_rate: u32, secs: f32) -> Vec<f32> {
    let sr = sample_rate as f32;
    let n = (sr * secs) as usize;
    let mut out = vec![0.0_f32; n];
    for (note_idx, midi) in midis.iter().enumerate() {
        let f0 = midi_to_freq(*midi as f32);
        let detune = 1.0 + 0.0006 * note_idx as f32;
        for h in 1..=8 {
            let freq = f0 * h as f32 * detune;
            if freq > sr * 0.45 {
                break;
            }
            let amp = 1.0 / (h as f32).powf(1.25);
            let phase = 0.37 * (note_idx * 7 + h * 3) as f32;
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f32 / sr;
                *sample += amp * (std::f32::consts::TAU * freq * t + phase).sin();
            }
        }
    }
    let peak = out
        .iter()
        .fold(0.0_f32, |acc, v| acc.max(v.abs()))
        .max(1e-6);
    let target = 0.28;
    let attack = (0.02 * sr).max(1.0);
    for (i, sample) in out.iter_mut().enumerate() {
        let env = (i as f32 / attack).min(1.0) * (1.0 - 0.25 * i as f32 / n as f32);
        *sample = *sample / peak * target * env;
    }
    out
}

/// Afinação MIDI típica de cada acorde em posição aberta/barre, usada para
/// gerar os sinais sintéticos de teste e da demonstração.
pub fn chord_midi_voicing(chord: Chord) -> Vec<u8> {
    use crate::music::shapes::shape_for;
    use crate::music::theory::STANDARD_TUNING_MIDI;
    shape_for(chord)
        .frets
        .iter()
        .enumerate()
        .filter_map(|(string, fret)| {
            if *fret < 0 {
                None
            } else {
                Some(STANDARD_TUNING_MIDI[string] + *fret as u8)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::chord::Chord;

    fn analyze_synth(symbol: &str) -> (SpectralFrame, Option<ChordMatch>) {
        let chord = Chord::from_symbol(symbol).expect(symbol);
        let voicing = chord_midi_voicing(chord);
        let audio = synthesize_chord(&voicing, 44_100, 0.26);
        let mut analyzer = ChromaAnalyzer::new(44_100);
        // Usa o final do sinal (depois do ataque) em um quadro do tamanho da FFT.
        let start = audio.len().saturating_sub(analyzer.fft_size());
        let frame = analyzer.analyze(&audio[start..]);
        let matched = frame.chord_match();
        (frame, matched)
    }

    fn describe(symbol: &str, frame: &SpectralFrame, matched: &Option<ChordMatch>) -> String {
        let chroma: Vec<String> = frame
            .chroma
            .iter()
            .enumerate()
            .map(|(i, v)| format!("{}:{:.2}", crate::music::theory::pc_label(i as u8), v))
            .collect();
        format!(
            "{symbol} -> {:?} (conf {:.2}, score {:.2}, 2º {:?} {:.2}, baixo {:?})\n  {}",
            matched.as_ref().map(|m| m.chord.symbol()),
            matched.as_ref().map(|m| m.confidence).unwrap_or(0.0),
            matched.as_ref().map(|m| m.score).unwrap_or(0.0),
            matched
                .as_ref()
                .and_then(|m| m.runner_up)
                .map(|c| c.symbol()),
            matched.as_ref().map(|m| m.runner_up_score).unwrap_or(0.0),
            frame.bass,
            chroma.join(" ")
        )
    }

    #[test]
    fn recognizes_common_open_chords() {
        let mut failures = Vec::new();
        for symbol in ["C", "G", "D", "Em", "Am", "E", "A", "F"] {
            let (frame, matched) = analyze_synth(symbol);
            let ok = matched
                .as_ref()
                .is_some_and(|m| m.chord.symbol() == symbol && m.confidence > 0.55);
            if !ok {
                failures.push(describe(symbol, &frame, &matched));
            }
        }
        assert!(failures.is_empty(), "falhas:\n{}", failures.join("\n"));
    }

    #[test]
    fn recognizes_minor_and_barre_chords() {
        let mut failures = Vec::new();
        for (input, expected) in [
            ("Bm", "Bm"),
            ("F#m", "F#m"),
            ("C#m", "C#m"),
            ("G#m", "G#m"),
            ("A#", "A#"),
            ("B", "B"),
            ("C#", "C#"),
            ("Gm", "Gm"),
            ("Fm", "Fm"),
        ] {
            let (frame, matched) = analyze_synth(input);
            let ok = matched
                .as_ref()
                .is_some_and(|m| m.chord.symbol() == expected && m.confidence > 0.5);
            if !ok {
                failures.push(describe(input, &frame, &matched));
            }
        }
        assert!(failures.is_empty(), "falhas:\n{}", failures.join("\n"));
    }

    #[test]
    fn recognizes_sevenths_and_suspensions() {
        let mut failures = Vec::new();
        for symbol in [
            "G7", "D7", "A7", "E7", "C7", "Cmaj7", "Fmaj7", "Dmaj7", "Am7", "Dm7", "Em7", "Dsus4",
            "Asus2", "Csus4",
        ] {
            let (frame, matched) = analyze_synth(symbol);
            let ok = matched
                .as_ref()
                .is_some_and(|m| m.chord.symbol() == symbol && m.confidence > 0.5);
            if !ok {
                failures.push(describe(symbol, &frame, &matched));
            }
        }
        assert!(failures.is_empty(), "falhas:\n{}", failures.join("\n"));
    }

    #[test]
    fn silence_is_silent() {
        let mut analyzer = ChromaAnalyzer::new(44_100);
        let frame = analyzer.analyze(&vec![0.0; 4096]);
        assert!(frame.silent);
        assert!(frame.chord_match().is_none());
    }
}
