//! Detecção de altura monofônica pelo algoritmo YIN.

use crate::music::theory::freq_to_midi;

#[derive(Clone, Debug, PartialEq)]
pub struct PitchEstimate {
    pub frequency: f32,
    /// Confiança do YIN (1 - mínimo da função de diferença normalizada).
    pub confidence: f32,
    /// Altura contínua em semitons MIDI (A4 = 69).
    pub midi: f32,
    pub nearest_midi: u8,
    /// Desvio em cents em relação à nota temperada mais próxima (-50 a +50).
    pub cents: f32,
}

pub fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

pub fn rms_dbfs(samples: &[f32]) -> f32 {
    20.0 * rms(samples).max(1e-6).log10()
}

/// Estima a altura dominante de um quadro de áudio.
///
/// `min_freq`/`max_freq` delimitam a busca (padrão 55–1200 Hz, cobrindo do
/// violão à região melódica). Retorna `None` para silêncio ou sinal sem
/// periodicidade clara.
pub fn detect_pitch(
    samples: &[f32],
    sample_rate: u32,
    min_freq: f32,
    max_freq: f32,
) -> Option<PitchEstimate> {
    if samples.len() < 512 || sample_rate == 0 {
        return None;
    }
    let level = rms(samples);
    if level < 0.0022 {
        return None;
    }

    let n = samples.len();
    let mean = samples.iter().sum::<f32>() / n as f32;
    let x: Vec<f32> = samples.iter().map(|s| s - mean).collect();

    let min_tau = ((sample_rate as f32 / max_freq).floor() as usize).max(2);
    let max_tau = ((sample_rate as f32 / min_freq).ceil() as usize).min(n / 2);
    if max_tau <= min_tau + 2 {
        return None;
    }
    let window = n - max_tau;

    // Função de diferença: d(tau) = sum_{j < W} (x[j] - x[j + tau])^2
    let mut diff = vec![0.0_f32; max_tau + 1];
    for tau in 1..=max_tau {
        let mut sum = 0.0_f32;
        for j in 0..window {
            let delta = x[j] - x[j + tau];
            sum += delta * delta;
        }
        diff[tau] = sum;
    }

    // Média cumulativa normalizada (CMND).
    let mut cmnd = vec![1.0_f32; max_tau + 1];
    let mut running = 0.0_f32;
    for tau in 1..=max_tau {
        running += diff[tau];
        cmnd[tau] = if running > 1e-12 {
            diff[tau] * tau as f32 / running
        } else {
            1.0
        };
    }

    // Primeiro vale abaixo do limiar absoluto; se não houver, usa o mínimo global.
    const THRESHOLD: f32 = 0.16;
    let mut best_tau = None;
    let mut tau = min_tau;
    while tau <= max_tau {
        if cmnd[tau] < THRESHOLD {
            while tau < max_tau && cmnd[tau + 1] < cmnd[tau] {
                tau += 1;
            }
            best_tau = Some(tau);
            break;
        }
        tau += 1;
    }
    let best_tau = match best_tau {
        Some(t) => t,
        None => {
            let (mut idx, mut val) = (min_tau, f32::INFINITY);
            for (t, v) in cmnd.iter().enumerate().take(max_tau + 1).skip(min_tau) {
                if *v < val {
                    val = *v;
                    idx = t;
                }
            }
            if val > 0.42 {
                return None;
            }
            idx
        }
    };

    // Interpolação parabólica em torno do vale.
    let refined_tau = if best_tau > 1 && best_tau < max_tau {
        let s0 = cmnd[best_tau - 1];
        let s1 = cmnd[best_tau];
        let s2 = cmnd[best_tau + 1];
        let denom = s0 - 2.0 * s1 + s2;
        if denom.abs() > 1e-9 {
            let shift = (0.5 * (s0 - s2) / denom).clamp(-1.0, 1.0);
            best_tau as f32 + shift
        } else {
            best_tau as f32
        }
    } else {
        best_tau as f32
    };

    let frequency = sample_rate as f32 / refined_tau;
    if !(min_freq..=max_freq).contains(&frequency) {
        return None;
    }
    let confidence = (1.0 - cmnd[best_tau]).clamp(0.0, 1.0);
    if confidence < 0.55 {
        return None;
    }
    let midi = freq_to_midi(frequency);
    let nearest_midi = midi.round().clamp(0.0, 127.0) as u8;
    let cents = ((midi - nearest_midi as f32) * 100.0).clamp(-50.0, 50.0);

    Some(PitchEstimate {
        frequency,
        confidence,
        midi,
        nearest_midi,
        cents,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn sine(freq: f32, sr: u32, secs: f32) -> Vec<f32> {
        let n = (sr as f32 * secs) as usize;
        (0..n)
            .map(|i| 0.2 * (TAU * freq * i as f32 / sr as f32).sin())
            .collect()
    }

    #[test]
    fn detects_concert_a() {
        let samples = sine(440.0, 44_100, 0.1);
        let est = detect_pitch(&samples, 44_100, 55.0, 1200.0).expect("A4");
        assert!(
            (est.frequency - 440.0).abs() < 1.0,
            "freq {}",
            est.frequency
        );
        assert_eq!(est.nearest_midi, 69);
        assert!(est.cents.abs() < 4.0, "cents {}", est.cents);
        assert!(est.confidence > 0.9);
    }

    #[test]
    fn detects_low_e_and_detuned_note() {
        let low_e = sine(82.41, 44_100, 0.12);
        let est = detect_pitch(&low_e, 44_100, 55.0, 1200.0).expect("E2");
        assert_eq!(est.nearest_midi, 40);
        assert!(est.cents.abs() < 6.0);

        // Sol3 ligeiramente desafinado para baixo (~ -22 cents).
        let g3 = 196.0 * 2.0_f32.powf(-22.0 / 1200.0);
        let samples = sine(g3, 48_000, 0.1);
        let est = detect_pitch(&samples, 48_000, 55.0, 1200.0).expect("G3");
        assert_eq!(est.nearest_midi, 55);
        assert!((est.cents + 22.0).abs() < 5.0, "cents {}", est.cents);
    }

    #[test]
    fn rejects_silence_and_noise() {
        assert!(detect_pitch(&vec![0.0; 4096], 44_100, 55.0, 1200.0).is_none());
        // Ruído branco determinístico e fraco.
        let mut state = 0x1234_5678u32;
        let noise: Vec<f32> = (0..4096)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                ((state >> 8) as f32 / 16_777_215.0 - 0.5) * 0.3
            })
            .collect();
        let result = detect_pitch(&noise, 44_100, 55.0, 1200.0);
        assert!(result.is_none() || result.unwrap().confidence < 0.7);
    }
}
