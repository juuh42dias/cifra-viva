//! Letra com cifra: acordes desenhados sobre as palavras, com quebra de linha
//! automática e destaque do acorde que está soando.

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Sense, StrokeKind, Ui, Vec2};

use crate::lyrics::SongSheet;
use crate::music::chord::Chord;
use crate::theme::{self, font, Weight, INK, SIGNAL, WHITE};

const WORD_SIZE: f32 = 16.0;
const WORD_H: f32 = 23.0;
const CHORD_SIZE: f32 = 14.0;
const CHORD_BOX_H: f32 = 20.0;
const CHORD_AREA: f32 = 22.5;
const CHIP_PAD: f32 = 6.0;
const ROW_GAP: f32 = 7.5;
const SPACER_H: f32 = 12.0;

struct VWord {
    x: f32,
    text: String,
}

struct VChord {
    x: f32,
    chord: Chord,
}

struct VRow {
    words: Vec<VWord>,
    chords: Vec<VChord>,
    chord_area: f32,
    height: f32,
    spacer: bool,
}

#[allow(clippy::needless_range_loop)]
fn build_rows(ui: &Ui, sheet: &SongSheet, max_width: f32) -> Vec<VRow> {
    let word_font = font(Weight::Regular, WORD_SIZE);
    let chord_font = font(Weight::Bold, CHORD_SIZE);
    let space_w = (theme::measure(ui, "a a", word_font.clone())
        - 2.0 * theme::measure(ui, "a", word_font.clone()))
    .max(3.0);

    let mut rows: Vec<VRow> = Vec::new();

    for line in &sheet.lines {
        let words: Vec<&str> = line.words();
        if words.is_empty() {
            rows.push(VRow {
                words: Vec::new(),
                chords: Vec::new(),
                chord_area: 0.0,
                height: SPACER_H,
                spacer: true,
            });
            continue;
        }

        // Distribui os acordes por palavra (índice limitado ao número de palavras).
        let mut chords_by_word: Vec<Vec<Chord>> = vec![Vec::new(); words.len()];
        for placement in &line.chords {
            let wi = placement.word.min(words.len() - 1);
            chords_by_word[wi].push(placement.chord);
        }

        // Particiona as palavras em linhas visuais que caibam em max_width.
        let widths: Vec<f32> = words
            .iter()
            .map(|w| theme::measure(ui, w, word_font.clone()))
            .collect();
        let mut ranges: Vec<(usize, usize)> = Vec::new();
        let mut start = 0usize;
        let mut cursor = 0.0_f32;
        for wi in 0..words.len() {
            if wi == start {
                cursor = widths[wi];
            } else {
                let candidate = cursor + space_w + widths[wi];
                if candidate > max_width && start < wi {
                    ranges.push((start, wi));
                    start = wi;
                    cursor = widths[wi];
                } else {
                    cursor = candidate;
                }
            }
        }
        ranges.push((start, words.len()));

        for (first, end) in ranges {
            let mut vwords = Vec::new();
            let mut x = 0.0_f32;
            for wi in first..end {
                if wi > first {
                    x += space_w;
                }
                vwords.push(VWord {
                    x,
                    text: words[wi].to_string(),
                });
                x += widths[wi];
            }

            // Posiciona os acordes das palavras desta linha, evitando colisões.
            let mut vchords: Vec<VChord> = Vec::new();
            let mut prev_end = -4.0_f32;
            let mut cursor_x = 0.0_f32;
            for wi in first..end {
                let word_x = cursor_x;
                cursor_x += widths[wi] + space_w;
                for chord in &chords_by_word[wi] {
                    let symbol = chord.symbol();
                    let box_w = theme::measure(ui, &symbol, chord_font.clone()) + 2.0 * CHIP_PAD;
                    let mut box_x = (word_x - CHIP_PAD).max(0.0);
                    if box_x < prev_end + 3.0 {
                        box_x = prev_end + 3.0;
                    }
                    if box_x + box_w > max_width {
                        box_x = (max_width - box_w).max(prev_end + 3.0);
                    }
                    // Se ainda assim não couber após o anterior, aceita leve overflow
                    // em vez de sobrepor (situação rara: muitas cifras em linha curta).
                    vchords.push(VChord {
                        x: box_x,
                        chord: *chord,
                    });
                    prev_end = box_x + box_w;
                }
            }
            let chord_area = if vchords.is_empty() { 0.0 } else { CHORD_AREA };
            let height = chord_area + WORD_H + ROW_GAP;
            rows.push(VRow {
                words: vwords,
                chords: vchords,
                chord_area,
                height,
                spacer: false,
            });
        }
    }
    rows
}

/// Desenha a letra com cifras dentro do espaço disponível (normalmente dentro
/// de uma `ScrollArea`). Retorna a altura total ocupada.
pub fn lyrics_view(ui: &mut Ui, sheet: &SongSheet, active_chord: Option<Chord>) -> f32 {
    let width = ui.available_width().max(200.0);
    let rows = build_rows(ui, sheet, width);
    let total_h: f32 = rows.iter().map(|r| r.height).sum::<f32>() + 8.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::hover());
    let painter = ui.painter().clone();
    let word_font = font(Weight::Regular, WORD_SIZE);
    let chord_font = font(Weight::Bold, CHORD_SIZE);

    let mut y = rect.top() + 2.0;
    for row in &rows {
        if row.spacer {
            y += row.height;
            continue;
        }
        for chord in &row.chords {
            let symbol = chord.chord.symbol();
            let text_w = theme::measure(ui, &symbol, chord_font.clone());
            let box_w = text_w + 2.0 * CHIP_PAD;
            let box_rect = Rect::from_min_size(
                Pos2::new(rect.left() + chord.x, y),
                Vec2::new(box_w, CHORD_BOX_H),
            );
            let is_active = active_chord == Some(chord.chord);
            if is_active {
                painter.rect_filled(box_rect, CornerRadius::same(6), SIGNAL);
                painter.rect_stroke(
                    box_rect,
                    CornerRadius::same(6),
                    egui::Stroke::new(1.0, theme::alpha(INK, 40)),
                    StrokeKind::Inside,
                );
            }
            painter.text(
                box_rect.center(),
                Align2::CENTER_CENTER,
                symbol,
                chord_font.clone(),
                if is_active { WHITE } else { theme::SIGNAL_DARK },
            );
        }
        let lyric_top = y + row.chord_area;
        for word in &row.words {
            painter.text(
                Pos2::new(rect.left() + word.x, lyric_top),
                Align2::LEFT_TOP,
                &word.text,
                word_font.clone(),
                INK,
            );
        }
        y += row.height;
    }
    total_h
}
