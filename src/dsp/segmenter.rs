//! Estabilização temporal: transforma quadros ruidosos em acordes estáveis.

use crate::dsp::chroma::SpectralFrame;
use crate::music::chord::{Chord, ChordMatch};

#[derive(Clone, Debug)]
struct Pending {
    chord: Chord,
    since_ms: u64,
    last_seen_ms: u64,
    conf_sum: f32,
    conf_count: u32,
}

#[derive(Clone, Debug)]
struct Current {
    chord: Chord,
    confidence: f32,
    last_seen_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SegmenterOutput {
    /// Acorde estável atual, se houver.
    pub current_chord: Option<Chord>,
    pub current_confidence: f32,
    /// Preenchido apenas no quadro em que um novo acorde estável é aceito.
    pub new_stable_chord: Option<Chord>,
    /// Candidato ainda em confirmação (para depuração/UI).
    pub pending_chord: Option<Chord>,
}

pub struct ChordSegmenter {
    stable_ms: u64,
    min_confidence: f32,
    gap_ms: u64,
    silence_reset_ms: u64,
    pending: Option<Pending>,
    current: Option<Current>,
}

impl ChordSegmenter {
    pub fn new(stable_ms: u64, min_confidence: f32) -> Self {
        Self {
            stable_ms,
            min_confidence,
            gap_ms: 180,
            silence_reset_ms: 1_100,
            pending: None,
            current: None,
        }
    }

    pub fn default_settings() -> Self {
        Self::new(320, 0.56)
    }

    pub fn reset(&mut self) {
        self.pending = None;
        self.current = None;
    }

    pub fn current(&self) -> Option<Chord> {
        self.current.as_ref().map(|c| c.chord)
    }

    fn candidate(
        frame: &SpectralFrame,
        matched: &Option<ChordMatch>,
        min_confidence: f32,
    ) -> Option<(Chord, f32)> {
        if frame.silent {
            return None;
        }
        let m = matched.as_ref()?;
        if m.confidence >= min_confidence {
            Some((m.chord, m.confidence))
        } else {
            None
        }
    }

    /// Processa um quadro espectral com timestamp monotônico em milissegundos.
    pub fn process(
        &mut self,
        now_ms: u64,
        frame: &SpectralFrame,
        matched: &Option<ChordMatch>,
    ) -> SegmenterOutput {
        let candidate = Self::candidate(frame, matched, self.min_confidence);
        let mut new_stable = None;
        let mut pending_out = None;

        match candidate {
            Some((chord, conf)) => {
                let is_current = self.current.as_ref().is_some_and(|c| c.chord == chord);
                if is_current {
                    if let Some(cur) = self.current.as_mut() {
                        // Suaviza a confiança exibida.
                        cur.confidence = 0.75 * cur.confidence + 0.25 * conf;
                        cur.last_seen_ms = now_ms;
                    }
                    self.pending = None;
                } else {
                    let same_pending = self.pending.as_ref().is_some_and(|p| p.chord == chord);
                    if same_pending {
                        let p = self.pending.as_mut().expect("pending");
                        p.last_seen_ms = now_ms;
                        p.conf_sum += conf;
                        p.conf_count += 1;
                    } else {
                        self.pending = Some(Pending {
                            chord,
                            since_ms: now_ms,
                            last_seen_ms: now_ms,
                            conf_sum: conf,
                            conf_count: 1,
                        });
                    }
                    let ready = self
                        .pending
                        .as_ref()
                        .is_some_and(|p| now_ms.saturating_sub(p.since_ms) >= self.stable_ms);
                    if ready {
                        let p = self.pending.take().expect("pending");
                        let avg_conf = p.conf_sum / p.conf_count as f32;
                        self.current = Some(Current {
                            chord: p.chord,
                            confidence: avg_conf,
                            last_seen_ms: now_ms,
                        });
                        new_stable = Some(p.chord);
                    }
                }
            }
            None => {
                // Pequenas falhas não derrubam um candidato em confirmação.
                if let Some(p) = &self.pending {
                    if now_ms.saturating_sub(p.last_seen_ms) > self.gap_ms {
                        self.pending = None;
                    }
                }
                // O acorde atual permanece durante pausas curtas.
                if let Some(cur) = &self.current {
                    if now_ms.saturating_sub(cur.last_seen_ms) >= self.silence_reset_ms {
                        self.current = None;
                    }
                }
            }
        }

        if let Some(p) = &self.pending {
            pending_out = Some(p.chord);
        }

        SegmenterOutput {
            current_chord: self.current.as_ref().map(|c| c.chord),
            current_confidence: self.current.as_ref().map(|c| c.confidence).unwrap_or(0.0),
            new_stable_chord: new_stable,
            pending_chord: pending_out,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::chord::Quality;

    fn chord(sym: &str) -> Chord {
        Chord::from_symbol(sym).unwrap()
    }

    fn ready(c: Chord, conf: f32) -> (SpectralFrame, Option<ChordMatch>) {
        let mut frame = SpectralFrame::silent();
        frame.silent = false;
        frame.chroma[0] = 1.0;
        let matched = Some(ChordMatch {
            chord: c,
            score: 0.9,
            confidence: conf,
            runner_up: Some(Chord::new(7, Quality::Major)),
            runner_up_score: 0.7,
        });
        (frame, matched)
    }

    fn silent() -> (SpectralFrame, Option<ChordMatch>) {
        (SpectralFrame::silent(), None)
    }

    #[test]
    fn accepts_only_after_stable_window() {
        let mut seg = ChordSegmenter::new(300, 0.56);
        let g = chord("G");
        let (frame, matched) = ready(g, 0.9);
        let mut t = 1000;
        assert_eq!(seg.process(t, &frame, &matched).new_stable_chord, None);
        t += 100;
        assert_eq!(seg.process(t, &frame, &matched).new_stable_chord, None);
        t += 100;
        assert_eq!(seg.process(t, &frame, &matched).new_stable_chord, None);
        t += 100;
        let out = seg.process(t, &frame, &matched);
        assert_eq!(out.new_stable_chord, Some(g));
        assert_eq!(out.current_chord, Some(g));
        t += 100;
        let out = seg.process(t, &frame, &matched);
        assert_eq!(out.new_stable_chord, None, "não deve duplicar o evento");
        assert_eq!(out.current_chord, Some(g));
    }

    #[test]
    fn brief_candidates_do_not_replace_current() {
        let mut seg = ChordSegmenter::new(300, 0.56);
        let g = chord("G");
        let d = chord("D");
        let (fg, mg) = ready(g, 0.9);
        let (fd, md) = ready(d, 0.9);
        // Sol fica estável: 0, 150 e 300 ms.
        seg.process(0, &fg, &mg);
        seg.process(150, &fg, &mg);
        let out = seg.process(300, &fg, &mg);
        assert_eq!(out.new_stable_chord, Some(g));
        assert_eq!(seg.current(), Some(g));

        // Ré aparece por 200 ms e some: não deve virar acorde atual.
        seg.process(400, &fd, &md);
        seg.process(500, &fd, &md);
        let out = seg.process(600, &fg, &mg);
        assert_eq!(out.new_stable_chord, None);
        assert_eq!(out.current_chord, Some(g));

        // Ré agora fica estável por 300 ms (700 -> 1000).
        assert_eq!(seg.process(700, &fd, &md).new_stable_chord, None);
        assert_eq!(seg.process(800, &fd, &md).new_stable_chord, None);
        assert_eq!(seg.process(900, &fd, &md).new_stable_chord, None);
        let out = seg.process(1000, &fd, &md);
        assert_eq!(out.new_stable_chord, Some(d));
        assert_eq!(out.current_chord, Some(d));
    }

    #[test]
    fn low_confidence_is_ignored() {
        let mut seg = ChordSegmenter::new(200, 0.56);
        let g = chord("G");
        let (frame, matched) = ready(g, 0.4);
        for t in [0, 100, 200, 300, 400] {
            let out = seg.process(t, &frame, &matched);
            assert_eq!(out.current_chord, None);
            assert_eq!(out.new_stable_chord, None);
        }
    }

    #[test]
    fn silence_clears_current_after_hold() {
        let mut seg = ChordSegmenter::new(200, 0.56);
        let g = chord("G");
        let (fg, mg) = ready(g, 0.9);
        let (fs, ms) = silent();
        seg.process(0, &fg, &mg);
        seg.process(200, &fg, &mg);
        assert_eq!(seg.current(), Some(g));
        // 500 ms de silêncio: ainda segura o acorde.
        let out = seg.process(700, &fs, &ms);
        assert_eq!(out.current_chord, Some(g));
        // Mais de 1,1 s depois da última evidência: limpa.
        let out = seg.process(1400, &fs, &ms);
        assert_eq!(out.current_chord, None);
    }

    #[test]
    fn short_gap_does_not_reset_pending() {
        let mut seg = ChordSegmenter::new(300, 0.56);
        let g = chord("G");
        let (fg, mg) = ready(g, 0.9);
        let (fs, ms) = silent();
        seg.process(0, &fg, &mg);
        seg.process(100, &fs, &ms); // falha curta
        seg.process(200, &fg, &mg);
        let out = seg.process(300, &fg, &mg);
        assert_eq!(out.new_stable_chord, Some(g));
    }
}
