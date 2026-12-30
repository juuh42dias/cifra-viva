//! Acordes: vocabulário, modelos de cromagrama e reconhecimento.

use super::theory::{pc_from_name, pc_label};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Quality {
    Major,
    Minor,
    Dominant7,
    Major7,
    Minor7,
    Sus2,
    Sus4,
    Dim,
}

impl Quality {
    pub const ALL: [Quality; 8] = [
        Quality::Major,
        Quality::Minor,
        Quality::Dominant7,
        Quality::Major7,
        Quality::Minor7,
        Quality::Sus2,
        Quality::Sus4,
        Quality::Dim,
    ];

    pub fn suffix(self) -> &'static str {
        match self {
            Quality::Major => "",
            Quality::Minor => "m",
            Quality::Dominant7 => "7",
            Quality::Major7 => "maj7",
            Quality::Minor7 => "m7",
            Quality::Sus2 => "sus2",
            Quality::Sus4 => "sus4",
            Quality::Dim => "dim",
        }
    }

    pub fn label_pt(self) -> &'static str {
        match self {
            Quality::Major => "maior",
            Quality::Minor => "menor",
            Quality::Dominant7 => "sétima dominante",
            Quality::Major7 => "sétima maior",
            Quality::Minor7 => "menor com sétima",
            Quality::Sus2 => "suspenso (2ª)",
            Quality::Sus4 => "suspenso (4ª)",
            Quality::Dim => "diminuto",
        }
    }

    /// Intervalos em semitons a partir da fundamental.
    pub fn intervals(self) -> &'static [u8] {
        match self {
            Quality::Major => &[0, 4, 7],
            Quality::Minor => &[0, 3, 7],
            Quality::Dominant7 => &[0, 4, 7, 10],
            Quality::Major7 => &[0, 4, 7, 11],
            Quality::Minor7 => &[0, 3, 7, 10],
            Quality::Sus2 => &[0, 2, 7],
            Quality::Sus4 => &[0, 5, 7],
            Quality::Dim => &[0, 3, 6],
        }
    }

    /// Peso relativo de cada nota do acorde no cromagrama.
    fn weights(self) -> &'static [f32] {
        match self {
            Quality::Major => &[1.0, 0.90, 0.84],
            Quality::Minor => &[1.0, 0.88, 0.84],
            Quality::Dominant7 => &[1.0, 0.84, 0.76, 0.88],
            Quality::Major7 => &[1.0, 0.84, 0.76, 0.80],
            Quality::Minor7 => &[1.0, 0.86, 0.76, 0.86],
            Quality::Sus2 => &[1.0, 0.82, 0.84],
            Quality::Sus4 => &[1.0, 0.84, 0.84],
            Quality::Dim => &[1.0, 0.86, 0.84],
        }
    }

    fn template_norm(self) -> f32 {
        self.weights().iter().map(|w| w * w).sum::<f32>().sqrt()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Chord {
    pub root: u8,
    pub quality: Quality,
}

impl Chord {
    pub fn new(root: u8, quality: Quality) -> Self {
        Self {
            root: root % 12,
            quality,
        }
    }

    pub fn symbol(self) -> String {
        format!("{}{}", pc_label(self.root), self.quality.suffix())
    }

    pub fn tones(self) -> Vec<u8> {
        self.quality
            .intervals()
            .iter()
            .map(|i| (self.root + i) % 12)
            .collect()
    }

    pub fn tone_names(self) -> String {
        self.tones()
            .iter()
            .map(|pc| pc_label(*pc))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn from_symbol(symbol: &str) -> Option<Self> {
        let symbol = symbol.trim();
        if symbol.is_empty() {
            return None;
        }
        // Tenta sufixos do mais longo para o mais curto.
        let mut suffixes: Vec<(&str, Quality)> = vec![
            ("maj7", Quality::Major7),
            ("sus2", Quality::Sus2),
            ("sus4", Quality::Sus4),
            ("dim", Quality::Dim),
            ("m7", Quality::Minor7),
            ("7", Quality::Dominant7),
            ("m", Quality::Minor),
            ("", Quality::Major),
        ];
        suffixes.sort_by_key(|(s, _)| std::cmp::Reverse(s.len()));
        for (suffix, quality) in suffixes {
            if let Some(root) = symbol.strip_suffix(suffix) {
                if let Some(pc) = pc_from_name(root) {
                    return Some(Self::new(pc, quality));
                }
            }
        }
        None
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChordMatch {
    pub chord: Chord,
    /// Similaridade de cosseno com o modelo do acorde (0 a 1, com pequenos bônus).
    pub score: f32,
    /// Confiança combinando score e margem sobre o segundo colocado (0 a 1).
    pub confidence: f32,
    pub runner_up: Option<Chord>,
    pub runner_up_score: f32,
}

/// Vetor de 12 classes de altura normalizado (0 a 1).
pub type Chroma = [f32; 12];

/// Reconhece o acorde mais provável a partir do cromagrama.
///
/// `bass` é a classe de altura mais grave percebida, usada apenas como
/// desempate leve entre fundamental e inversão.
pub fn match_chord(chroma: &Chroma, bass: Option<u8>) -> Option<ChordMatch> {
    let norm_c = chroma.iter().map(|v| v * v).sum::<f32>().sqrt();
    if !norm_c.is_finite() || norm_c < 1e-4 {
        return None;
    }
    let max_c = chroma.iter().cloned().fold(0.0_f32, f32::max);
    if max_c < 0.02 {
        return None;
    }

    let mut scored: Vec<(Chord, f32)> = Vec::with_capacity(96);

    for root in 0..12u8 {
        for quality in Quality::ALL {
            let chord = Chord::new(root, quality);
            let intervals = quality.intervals();
            let weights = quality.weights();
            let mut dot = 0.0;
            for (interval, weight) in intervals.iter().zip(weights.iter()) {
                dot += chroma[((root + interval) % 12) as usize] * weight;
            }
            let raw = dot / (norm_c * quality.template_norm());
            // Bônus pequenos: a fundamental presente e, para tríades, o baixo
            // coincidindo com a fundamental. O baixo indica a raiz, não a
            // qualidade (não deve favorecer Cmaj7 sobre C, por exemplo).
            let root_energy = (chroma[root as usize] / max_c).clamp(0.0, 1.0);
            let mut score = raw + 0.015 * root_energy;
            if bass == Some(root)
                && matches!(
                    quality,
                    Quality::Major | Quality::Minor | Quality::Sus2 | Quality::Sus4
                )
            {
                score += 0.035;
            }
            scored.push((chord, score.min(1.06)));
        }
    }

    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (chord, score) = *scored.first()?;
    let (runner_up, runner_up_score) = scored
        .get(1)
        .map(|(c, s)| (Some(*c), *s))
        .unwrap_or((None, 0.0));
    let margin = (score - runner_up_score).max(0.0);
    let confidence =
        (score.min(1.0) * (0.60 + 0.40 * (margin / 0.12).clamp(0.0, 1.0))).clamp(0.0, 1.0);

    Some(ChordMatch {
        chord,
        score,
        confidence,
        runner_up,
        runner_up_score,
    })
}

/// Cromagrama ideal de um acorde, útil em testes e no modo demonstração.
pub fn chord_chroma(chord: Chord) -> Chroma {
    let mut chroma = [0.0_f32; 12];
    for (interval, weight) in chord
        .quality
        .intervals()
        .iter()
        .zip(chord.quality.weights().iter())
    {
        chroma[((chord.root + interval) % 12) as usize] = *weight;
    }
    let max = chroma.iter().cloned().fold(0.0_f32, f32::max).max(1e-6);
    for v in &mut chroma {
        *v /= max;
    }
    chroma
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbols_roundtrip() {
        for root in 0..12 {
            for quality in Quality::ALL {
                let chord = Chord::new(root, quality);
                assert_eq!(Chord::from_symbol(&chord.symbol()), Some(chord));
            }
        }
        assert_eq!(
            Chord::from_symbol("F#m7"),
            Some(Chord::new(6, Quality::Minor7))
        );
        assert_eq!(
            Chord::from_symbol("Bb"),
            Some(Chord::new(10, Quality::Major))
        );
    }

    #[test]
    fn recognizes_every_ideal_chord() {
        for root in 0..12 {
            for quality in Quality::ALL {
                let chord = Chord::new(root, quality);
                let chroma = chord_chroma(chord);
                let found = match_chord(&chroma, Some(root)).expect("acorde");
                assert_eq!(found.chord, chord, "esperava {}", chord.symbol());
                assert!(
                    found.score > 0.98,
                    "{}: score {} (2º {:?} {})",
                    chord.symbol(),
                    found.score,
                    found.runner_up.map(|c| c.symbol()),
                    found.runner_up_score
                );
                assert!(
                    found.confidence > 0.75,
                    "{}: confiança {} (score {}, 2º {:?} {})",
                    chord.symbol(),
                    found.confidence,
                    found.score,
                    found.runner_up.map(|c| c.symbol()),
                    found.runner_up_score
                );
            }
        }
    }

    #[test]
    fn silence_has_no_chord() {
        assert!(match_chord(&[0.0; 12], None).is_none());
    }
}
