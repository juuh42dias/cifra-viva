//! Posições de acordes para violão/guitarra em afinação padrão (E A D G B E).
//!
//! As cordas são indexadas da 6ª (mais grave) para a 1ª (mais aguda):
//! `frets[0]` é a corda mi grave e `frets[5]` é a corda mi aguda.
//! Valores: -1 = corda abafada, 0 = corda solta, n > 0 = casa n.

use super::chord::{Chord, Quality};
use super::theory::STANDARD_TUNING_MIDI;

pub const MUTED: i8 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Barre {
    pub fret: u8,
    /// Índice da corda inicial (0 = 6ª corda).
    pub from: u8,
    /// Índice da corda final (5 = 1ª corda).
    pub to: u8,
}

impl Barre {
    pub const fn new(fret: u8, from: u8, to: u8) -> Self {
        Self { fret, from, to }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChordShape {
    pub chord: Chord,
    /// Da 6ª para a 1ª corda.
    pub frets: [i8; 6],
    /// Dedo em cada corda: 0 = nenhum, 1 = indicador, 2 = médio, 3 = anelar, 4 = mínimo.
    pub fingers: [u8; 6],
    pub barre: Option<Barre>,
    /// Primeira casa mostrada no diagrama (1 quando o desenho começa na pestana).
    pub base_fret: u8,
}

impl ChordShape {
    fn from_parts(
        chord: Chord,
        frets: [i8; 6],
        mut fingers: [u8; 6],
        barre: Option<Barre>,
    ) -> Self {
        for (fret, finger) in frets.iter().zip(fingers.iter_mut()) {
            if *fret <= 0 {
                *finger = 0;
            }
        }
        let fretted: Vec<i8> = frets.iter().copied().filter(|f| *f > 0).collect();
        let max_fret = fretted.iter().copied().max().unwrap_or(0);
        let min_fret = fretted.iter().copied().min().unwrap_or(0);
        let base_fret = if max_fret <= 4 {
            1
        } else {
            min_fret.max(1) as u8
        };
        Self {
            chord,
            frets,
            fingers,
            barre,
            base_fret,
        }
    }

    /// Da 1ª (aguda) para a 6ª (grave), como na tablatura.
    pub fn frets_top_down(&self) -> [i8; 6] {
        let mut out = self.frets;
        out.reverse();
        out
    }

    /// Notas soadas (classe de altura) por corda, da 6ª para a 1ª.
    pub fn sounding_pitch_classes(&self) -> Vec<u8> {
        self.frets
            .iter()
            .enumerate()
            .filter_map(|(string, fret)| {
                if *fret < 0 {
                    None
                } else {
                    Some(((STANDARD_TUNING_MIDI[string] as i8 + *fret) % 12) as u8)
                }
            })
            .collect()
    }

    /// Representação compacta, ex.: "x32010".
    pub fn fret_string(&self) -> String {
        self.frets
            .iter()
            .map(|f| {
                if *f < 0 {
                    "x".to_string()
                } else {
                    f.to_string()
                }
            })
            .collect()
    }

    /// Texto curto para a legenda do diagrama.
    pub fn position_label(&self) -> String {
        if self.base_fret <= 1 {
            "Casa 1".to_string()
        } else {
            format!("Casa {}", self.base_fret)
        }
    }

    pub fn has_open_strings(&self) -> bool {
        self.frets.contains(&0)
    }
}

fn open_shape(root: u8, quality: Quality) -> Option<([i8; 6], [u8; 6], Option<Barre>)> {
    use Quality::*;
    let s = |frets: [i8; 6], fingers: [u8; 6], barre: Option<Barre>| Some((frets, fingers, barre));
    match (root, quality) {
        // Dó
        (0, Major) => s([-1, 3, 2, 0, 1, 0], [0, 3, 2, 0, 1, 0], None),
        (0, Dominant7) => s([-1, 3, 2, 3, 1, 0], [0, 3, 2, 4, 1, 0], None),
        (0, Major7) => s([-1, 3, 2, 0, 0, 0], [0, 3, 2, 0, 0, 0], None),
        (0, Sus2) => s([-1, 3, 0, 0, 3, 3], [0, 2, 0, 0, 3, 4], None),
        (0, Sus4) => s(
            [-1, 3, 3, 0, 1, 1],
            [0, 3, 4, 0, 1, 1],
            Some(Barre::new(1, 4, 5)),
        ),
        // Ré
        (2, Major) => s([-1, -1, 0, 2, 3, 2], [0, 0, 0, 1, 3, 2], None),
        (2, Minor) => s([-1, -1, 0, 2, 3, 1], [0, 0, 0, 2, 3, 1], None),
        (2, Dominant7) => s([-1, -1, 0, 2, 1, 2], [0, 0, 0, 2, 1, 3], None),
        (2, Major7) => s(
            [-1, -1, 0, 2, 2, 2],
            [0, 0, 0, 1, 1, 1],
            Some(Barre::new(2, 3, 5)),
        ),
        (2, Minor7) => s(
            [-1, -1, 0, 2, 1, 1],
            [0, 0, 0, 2, 1, 1],
            Some(Barre::new(1, 4, 5)),
        ),
        (2, Sus2) => s([-1, -1, 0, 2, 3, 0], [0, 0, 0, 1, 3, 0], None),
        (2, Sus4) => s([-1, -1, 0, 2, 3, 3], [0, 0, 0, 1, 3, 4], None),
        // Mi
        (4, Major) => s([0, 2, 2, 1, 0, 0], [0, 2, 3, 1, 0, 0], None),
        (4, Minor) => s([0, 2, 2, 0, 0, 0], [0, 2, 3, 0, 0, 0], None),
        (4, Dominant7) => s([0, 2, 0, 1, 0, 0], [0, 2, 0, 1, 0, 0], None),
        (4, Major7) => s([0, 2, 1, 1, 0, 0], [0, 3, 1, 2, 0, 0], None),
        (4, Minor7) => s([0, 2, 2, 0, 3, 0], [0, 2, 3, 0, 4, 0], None),
        (4, Sus2) => s([0, 2, 4, 4, 0, 0], [0, 1, 3, 4, 0, 0], None),
        (4, Sus4) => s([0, 2, 2, 2, 0, 0], [0, 1, 2, 3, 0, 0], None),
        // Fá
        (5, Major) => s(
            [1, 3, 3, 2, 1, 1],
            [1, 3, 4, 2, 1, 1],
            Some(Barre::new(1, 0, 5)),
        ),
        (5, Major7) => s([-1, -1, 3, 2, 1, 0], [0, 0, 3, 2, 1, 0], None),
        // Sol
        (7, Major) => s([3, 2, 0, 0, 0, 3], [2, 1, 0, 0, 0, 3], None),
        (7, Dominant7) => s([3, 2, 0, 0, 0, 1], [3, 2, 0, 0, 0, 1], None),
        (7, Major7) => s([3, 2, 0, 0, 0, 2], [3, 2, 0, 0, 0, 1], None),
        (7, Sus2) => s([3, 0, 0, 0, 3, 3], [2, 0, 0, 0, 3, 4], None),
        // Lá
        (9, Major) => s([-1, 0, 2, 2, 2, 0], [0, 0, 1, 2, 3, 0], None),
        (9, Minor) => s([-1, 0, 2, 2, 1, 0], [0, 0, 2, 3, 1, 0], None),
        (9, Dominant7) => s([-1, 0, 2, 0, 2, 0], [0, 0, 2, 0, 3, 0], None),
        (9, Major7) => s([-1, 0, 2, 1, 2, 0], [0, 0, 2, 1, 3, 0], None),
        (9, Minor7) => s([-1, 0, 2, 0, 1, 0], [0, 0, 2, 0, 1, 0], None),
        (9, Sus2) => s([-1, 0, 2, 2, 0, 0], [0, 0, 1, 2, 0, 0], None),
        (9, Sus4) => s([-1, 0, 2, 2, 3, 0], [0, 0, 1, 2, 3, 0], None),
        // Si
        (11, Dominant7) => s([-1, 2, 1, 2, 0, 2], [0, 2, 1, 3, 0, 4], None),
        _ => None,
    }
}

fn choose_lowest(
    mut candidates: Vec<([i8; 6], [u8; 6], Option<Barre>)>,
) -> Option<([i8; 6], [u8; 6], Option<Barre>)> {
    candidates.sort_by_key(|(frets, _, _)| {
        let max = frets.iter().copied().filter(|f| *f > 0).max().unwrap_or(0);
        let span = {
            let fretted: Vec<i8> = frets.iter().copied().filter(|f| *f > 0).collect();
            match (fretted.iter().min(), fretted.iter().max()) {
                (Some(a), Some(b)) => b - a,
                _ => 0,
            }
        };
        (max, span)
    });
    candidates.into_iter().next()
}

fn movable_candidates(chord: Chord) -> Vec<([i8; 6], [u8; 6], Option<Barre>)> {
    use Quality::*;
    let r6 = ((chord.root as i16 + 12 - 4) % 12) as i8; // fundamental na 6ª corda
    let r5 = ((chord.root as i16 + 12 - 9) % 12) as i8; // fundamental na 5ª corda
    let mut out = Vec::new();

    // Modelos com pestana na 6ª corda (formas de Mi).
    let e_shape = |frets: [i8; 6], fingers: [u8; 6], r: i8| {
        let barre = if r > 0 {
            Some(Barre::new(r as u8, 0, 5))
        } else {
            None
        };
        (frets, fingers, barre)
    };
    match chord.quality {
        Major => out.push(e_shape(
            [r6, r6 + 2, r6 + 2, r6 + 1, r6, r6],
            [1, 3, 4, 2, 1, 1],
            r6,
        )),
        Minor => out.push(e_shape(
            [r6, r6 + 2, r6 + 2, r6, r6, r6],
            [1, 3, 4, 1, 1, 1],
            r6,
        )),
        Dominant7 => out.push(e_shape(
            [r6, r6 + 2, r6, r6 + 1, r6, r6],
            [1, 3, 1, 2, 1, 1],
            r6,
        )),
        Major7 => out.push(e_shape(
            [r6, r6 + 2, r6 + 1, r6 + 1, r6, r6],
            [1, 4, 2, 3, 1, 1],
            r6,
        )),
        Minor7 => out.push(e_shape(
            [r6, r6 + 2, r6, r6, r6, r6],
            [1, 3, 1, 1, 1, 1],
            r6,
        )),
        Sus4 => out.push(e_shape(
            [r6, r6 + 2, r6 + 2, r6 + 2, r6, r6],
            [1, 3, 3, 3, 1, 1],
            r6,
        )),
        Sus2 => out.push(e_shape(
            [r6, r6 + 2, r6 + 4, r6 + 4, r6, r6],
            [1, 2, 3, 4, 1, 1],
            r6,
        )),
        Dim => {}
    }

    // Modelos com pestana na 5ª corda (formas de Lá).
    let a_shape = |mut frets: [i8; 6], fingers: [u8; 6], r: i8| {
        frets[0] = -1;
        let barre = if r > 0 {
            Some(Barre::new(r as u8, 1, 5))
        } else {
            None
        };
        (frets, fingers, barre)
    };
    match chord.quality {
        Major => out.push(a_shape(
            [-1, r5, r5 + 2, r5 + 2, r5 + 2, r5],
            [0, 1, 2, 3, 4, 1],
            r5,
        )),
        Minor => out.push(a_shape(
            [-1, r5, r5 + 2, r5 + 2, r5 + 1, r5],
            [0, 1, 3, 4, 2, 1],
            r5,
        )),
        Dominant7 => out.push(a_shape(
            [-1, r5, r5 + 2, r5, r5 + 2, r5],
            [0, 1, 3, 1, 4, 1],
            r5,
        )),
        Major7 => out.push(a_shape(
            [-1, r5, r5 + 2, r5 + 1, r5 + 2, r5],
            [0, 1, 3, 2, 4, 1],
            r5,
        )),
        Minor7 => out.push(a_shape(
            [-1, r5, r5 + 2, r5, r5 + 1, r5],
            [0, 1, 3, 1, 2, 1],
            r5,
        )),
        Sus4 => out.push(a_shape(
            [-1, r5, r5 + 2, r5 + 2, r5 + 3, r5],
            [0, 1, 2, 3, 4, 1],
            r5,
        )),
        Sus2 => out.push(a_shape(
            [-1, r5, r5 + 2, r5 + 2, r5, r5],
            [0, 1, 2, 3, 1, 1],
            r5,
        )),
        Dim => {
            // Forma diminuta de quatro cordas: x r (r+1) (r+2) (r+1) x.
            out.push((
                [-1, r5, r5 + 1, r5 + 2, r5 + 1, -1],
                [0, 1, 2, 4, 3, 0],
                None,
            ));
        }
    }

    out
}

/// Escolhe a posição mais confortável (menor casa máxima) para o acorde.
pub fn shape_for(chord: Chord) -> ChordShape {
    let parts = open_shape(chord.root, chord.quality)
        .or_else(|| choose_lowest(movable_candidates(chord)))
        .expect("todo acorde tem uma posição");
    ChordShape::from_parts(chord, parts.0, parts.1, parts.2)
}

/// Constrói uma posição a partir de dados explícitos (útil em testes e exemplos).
pub fn custom_shape(
    chord: Chord,
    frets: [i8; 6],
    fingers: [u8; 6],
    barre: Option<Barre>,
) -> ChordShape {
    ChordShape::from_parts(chord, frets, fingers, barre)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_matches_its_chord() {
        for root in 0..12u8 {
            for quality in Quality::ALL {
                let chord = Chord::new(root, quality);
                let shape = shape_for(chord);
                let tones = chord.tones();
                let sounding: Vec<u8> = shape
                    .sounding_pitch_classes()
                    .into_iter()
                    .map(|pc| pc % 12)
                    .collect();
                assert!(
                    sounding.len() >= 3,
                    "{} tem poucas cordas: {:?}",
                    chord.symbol(),
                    shape.frets
                );
                for pc in &sounding {
                    assert!(
                        tones.contains(pc),
                        "{}: nota {} não pertence ao acorde ({:?}) na posição {:?}",
                        chord.symbol(),
                        crate::music::theory::pc_label(*pc),
                        shape.frets,
                        shape.frets
                    );
                }
                // Em acordes de quatro notas a quinta pode ser omitida (ex.: C7 = x32310),
                // desde que fundamental, terça (ou suspensa) e sétima estejam presentes.
                let intervals = quality.intervals();
                let required: Vec<u8> = if intervals.len() == 4 {
                    vec![
                        (root + intervals[0]) % 12,
                        (root + intervals[1]) % 12,
                        (root + intervals[3]) % 12,
                    ]
                } else {
                    tones.clone()
                };
                for tone in &required {
                    assert!(
                        sounding.contains(tone),
                        "{}: falta a nota {} na posição {:?}",
                        chord.symbol(),
                        crate::music::theory::pc_label(*tone),
                        shape.frets
                    );
                }
            }
        }
    }

    #[test]
    fn well_known_open_shapes() {
        let c = shape_for(Chord::from_symbol("C").unwrap());
        assert_eq!(c.frets, [-1, 3, 2, 0, 1, 0]);
        let g = shape_for(Chord::from_symbol("G").unwrap());
        assert_eq!(g.frets, [3, 2, 0, 0, 0, 3]);
        let em = shape_for(Chord::from_symbol("Em").unwrap());
        assert_eq!(em.frets, [0, 2, 2, 0, 0, 0]);
        let f = shape_for(Chord::from_symbol("F").unwrap());
        assert_eq!(f.barre, Some(Barre::new(1, 0, 5)));
    }

    #[test]
    fn barre_chords_use_sensible_frets() {
        let bm = shape_for(Chord::from_symbol("Bm").unwrap());
        assert_eq!(bm.frets, [-1, 2, 4, 4, 3, 2]);
        assert_eq!(bm.barre, Some(Barre::new(2, 1, 5)));
        let fsharp_m = shape_for(Chord::from_symbol("F#m").unwrap());
        assert_eq!(fsharp_m.frets, [2, 4, 4, 2, 2, 2]);
        let bb = shape_for(Chord::from_symbol("Bb").unwrap());
        assert_eq!(bb.frets, [-1, 1, 3, 3, 3, 1]);
        let csharp_m = shape_for(Chord::from_symbol("C#m").unwrap());
        assert_eq!(csharp_m.frets, [-1, 4, 6, 6, 5, 4]);
        assert_eq!(csharp_m.base_fret, 4);
    }

    #[test]
    fn top_down_reverses_strings() {
        let c = shape_for(Chord::from_symbol("C").unwrap());
        assert_eq!(c.frets_top_down(), [0, 1, 0, 2, 3, -1]);
        assert_eq!(c.fret_string(), "x32010");
    }
}
