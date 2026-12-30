//! Fundamentos de altura: nomes, frequências e classes de altura.

pub const SHARP_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

pub const SOLFEGE_NAMES: [&str; 12] = [
    "Dó", "Dó#", "Ré", "Ré#", "Mi", "Fá", "Fá#", "Sol", "Sol#", "Lá", "Lá#", "Si",
];

/// Afinação padrão do violão/guitarra, da 6ª corda (mais grave) para a 1ª.
pub const STANDARD_TUNING_MIDI: [u8; 6] = [40, 45, 50, 55, 59, 64];
pub const STRING_LABELS_TOP_DOWN: [&str; 6] = ["e", "B", "G", "D", "A", "E"];
pub const STRING_LABELS_BOTTOM_UP: [&str; 6] = ["E", "A", "D", "G", "B", "e"];

pub fn pc_label(pc: u8) -> &'static str {
    SHARP_NAMES[(pc % 12) as usize]
}

pub fn solfege_label(pc: u8) -> &'static str {
    SOLFEGE_NAMES[(pc % 12) as usize]
}

pub fn pc_from_name(name: &str) -> Option<u8> {
    let name = name.trim();
    match name {
        "C" | "B#" => Some(0),
        "C#" | "Db" | "D♭" => Some(1),
        "D" => Some(2),
        "D#" | "Eb" | "E♭" => Some(3),
        "E" | "Fb" => Some(4),
        "F" | "E#" => Some(5),
        "F#" | "Gb" | "G♭" => Some(6),
        "G" => Some(7),
        "G#" | "Ab" | "A♭" => Some(8),
        "A" => Some(9),
        "A#" | "Bb" | "B♭" => Some(10),
        "B" | "Cb" => Some(11),
        _ => None,
    }
}

pub fn midi_to_freq(midi: f32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69.0) / 12.0)
}

pub fn freq_to_midi(freq: f32) -> f32 {
    69.0 + 12.0 * (freq / 440.0).log2()
}

/// Nome científico com oitava, ex.: 62 -> "D4".
pub fn midi_note_name(midi: u8) -> String {
    format!("{}{}", pc_label(midi % 12), (midi as i16 / 12) - 1)
}

/// Frequência de uma nota da escala bem temperada com referência A4 = 440 Hz.
pub fn note_frequency(pc: u8, octave: i32) -> f32 {
    let midi = ((octave + 1) * 12 + pc as i32) as f32;
    midi_to_freq(midi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a4_is_440() {
        assert!((midi_to_freq(69.0) - 440.0).abs() < 1e-3);
        assert!((freq_to_midi(440.0) - 69.0).abs() < 1e-5);
        assert_eq!(midi_note_name(69), "A4");
        assert_eq!(midi_note_name(60), "C4");
        assert_eq!(midi_note_name(40), "E2");
    }

    #[test]
    fn parses_common_spellings() {
        assert_eq!(pc_from_name("C#"), Some(1));
        assert_eq!(pc_from_name("Db"), Some(1));
        assert_eq!(pc_from_name("Bb"), Some(10));
        assert_eq!(pc_from_name("H"), None);
    }
}
