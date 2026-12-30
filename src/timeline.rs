//! Linha do tempo de acordes: a matéria-prima da tablatura e da cifra na letra.

use crate::music::chord::Chord;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineOrigin {
    /// Acordes vindos do microfone.
    Live,
    /// Progressão sintética carregada pelo botão "Carregar exemplo".
    Example,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineEvent {
    pub chord: Chord,
    pub confidence: f32,
    pub start_ms: u64,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Timeline {
    pub events: Vec<TimelineEvent>,
    pub origin: TimelineOrigin,
}

impl Default for Timeline {
    fn default() -> Self {
        Self::new()
    }
}

impl Timeline {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            origin: TimelineOrigin::Live,
        }
    }

    /// Progressão de demonstração (sintética, não veio do microfone).
    pub fn example() -> Self {
        let progression = [
            ("G", 900, 0.96),
            ("D", 900, 0.94),
            ("Em", 950, 0.95),
            ("C", 1000, 0.97),
        ];
        let mut start = 0u64;
        let mut events = Vec::new();
        for (symbol, duration, confidence) in progression {
            if let Some(chord) = Chord::from_symbol(symbol) {
                events.push(TimelineEvent {
                    chord,
                    confidence,
                    start_ms: start,
                    duration_ms: duration,
                });
                start += duration;
            }
        }
        Self {
            events,
            origin: TimelineOrigin::Example,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_example(&self) -> bool {
        self.origin == TimelineOrigin::Example && !self.events.is_empty()
    }

    pub fn clear(&mut self) {
        self.events.clear();
        self.origin = TimelineOrigin::Live;
    }

    pub fn chords(&self) -> Vec<Chord> {
        self.events.iter().map(|e| e.chord).collect()
    }

    /// Registra um novo acorde estável vindo do analisador.
    pub fn push_live(&mut self, chord: Chord, confidence: f32, at_ms: u64) {
        if self.origin == TimelineOrigin::Example {
            self.events.clear();
            self.origin = TimelineOrigin::Live;
        }
        if self.events.last().is_some_and(|e| e.chord == chord) {
            return;
        }
        self.events.push(TimelineEvent {
            chord,
            confidence,
            start_ms: at_ms,
            duration_ms: 0,
        });
    }

    /// Atualiza a duração do último evento enquanto o acorde atual permanece.
    pub fn update_current_duration(&mut self, chord: Chord, at_ms: u64) {
        if self.origin != TimelineOrigin::Live {
            return;
        }
        if let Some(last) = self.events.last_mut() {
            if last.chord == chord {
                last.duration_ms = at_ms.saturating_sub(last.start_ms);
            }
        }
    }

    /// Sequência legível, ex.: "G · D · Em · C".
    pub fn sequence_label(&self) -> String {
        if self.events.is_empty() {
            "—".to_string()
        } else {
            self.events
                .iter()
                .map(|e| e.chord.symbol())
                .collect::<Vec<_>>()
                .join(" · ")
        }
    }

    pub fn total_duration_ms(&self) -> u64 {
        self.events.iter().map(|e| e.duration_ms).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_events_replace_example_and_dedupe() {
        let mut timeline = Timeline::example();
        assert!(timeline.is_example());
        assert_eq!(timeline.chords().len(), 4);
        let g = Chord::from_symbol("G").unwrap();
        let d = Chord::from_symbol("D").unwrap();
        timeline.push_live(g, 0.9, 1000);
        assert!(!timeline.is_example());
        assert_eq!(timeline.chords(), vec![g]);
        timeline.update_current_duration(g, 1800);
        assert_eq!(timeline.events[0].duration_ms, 800);
        timeline.push_live(d, 0.85, 2000);
        timeline.push_live(d, 0.9, 2600);
        assert_eq!(timeline.chords(), vec![g, d]);
        timeline.update_current_duration(d, 3500);
        assert_eq!(timeline.events[1].duration_ms, 1500);
    }

    #[test]
    fn example_is_labelled_and_clear_resets_to_live() {
        let mut timeline = Timeline::example();
        assert_eq!(timeline.sequence_label(), "G · D · Em · C");
        timeline.clear();
        assert!(timeline.is_empty());
        assert!(!timeline.is_example());
        assert_eq!(timeline.sequence_label(), "—");
    }
}
