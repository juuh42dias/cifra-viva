//! Diagrama de acorde, mostrador de sintonia e cromagrama.

use eframe::egui::{
    Align2, Color32, CornerRadius, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2,
};

use crate::dsp::pitch::PitchEstimate;
use crate::music::chord::{Chord, Chroma};
use crate::music::shapes::ChordShape;
use crate::music::theory::{pc_label, SHARP_NAMES};
use crate::theme::{
    self, alpha, font, Weight, CARD_ALT, INK, INK_WELL, LINE, LINE_SOFT, MUTED, SIGNAL, TEAL,
    TEAL_DARK, WHITE,
};

// ---------------------------------------------------------------------------
// Diagrama de acorde
// ---------------------------------------------------------------------------

/// Desenha um diagrama de acorde (ou a grade vazia, se `shape` for `None`).
pub fn chord_diagram(ui: &mut Ui, shape: Option<&ChordShape>, size: Vec2) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    paint_chord_diagram(ui.painter(), rect, shape);
    if let Some(shape) = shape {
        let tooltip = format!(
            "{} · {} · cordas {} · dedilhado {}",
            shape.chord.symbol(),
            shape.position_label(),
            shape.fret_string(),
            finger_sequence(shape)
        );
        response.on_hover_text(tooltip)
    } else {
        response
    }
}

fn finger_sequence(shape: &ChordShape) -> String {
    shape
        .frets
        .iter()
        .zip(shape.fingers.iter())
        .map(|(fret, finger)| match (*fret, *finger) {
            (-1, _) => "x".to_string(),
            (0, _) => "0".to_string(),
            (f, 0) => format!("{f}"),
            (f, finger) => format!("{f}({finger})"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn paint_chord_diagram(painter: &Painter, rect: Rect, shape: Option<&ChordShape>) {
    let Some(shape) = shape else {
        paint_empty_diagram(painter, rect);
        return;
    };
    let marker_h = 25.0;
    let side_pad = 12.0;
    let grid = Rect::from_min_max(
        Pos2::new(rect.left() + side_pad + 8.0, rect.top() + marker_h),
        Pos2::new(rect.right() - side_pad, rect.bottom() - 6.0),
    );
    let string_x = |i: usize| -> f32 { grid.left() + grid.width() * i as f32 / 5.0 };
    let row_h = grid.height() / 5.0;
    let fret_y_center = |fret: i32| -> f32 {
        let row = (fret - shape.base_fret as i32) as f32;
        grid.top() + row_h * (row + 0.5)
    };
    let in_view = |fret: i32| -> bool {
        fret >= shape.base_fret as i32 && fret <= shape.base_fret as i32 + 4
    };

    // Grade: casas.
    for row in 0..=5 {
        let y = grid.top() + row_h * row as f32;
        let stroke = if row == 0 && shape.base_fret <= 1 {
            Stroke::new(4.0, INK)
        } else {
            Stroke::new(1.1, alpha(INK, 90))
        };
        painter.line_segment(
            [Pos2::new(grid.left(), y), Pos2::new(grid.right(), y)],
            stroke,
        );
    }
    // Cordas: da 6ª (esquerda) à 1ª (direita).
    let string_widths = [1.9, 1.65, 1.45, 1.25, 1.05, 0.9];
    for (i, width) in string_widths.iter().enumerate() {
        let x = string_x(i);
        painter.line_segment(
            [Pos2::new(x, grid.top()), Pos2::new(x, grid.bottom())],
            Stroke::new(*width, alpha(INK, 205)),
        );
    }
    // Marca da casa inicial quando o desenho não começa na pestana.
    if shape.base_fret > 1 {
        painter.text(
            Pos2::new(grid.left() - 9.0, grid.top() + 1.0),
            Align2::RIGHT_CENTER,
            format!("{}ª", shape.base_fret),
            font(Weight::MonoMedium, 10.5),
            MUTED,
        );
    }

    // Marcadores acima da grade: x para abafada, o para solta.
    let marker_y = grid.top() - marker_h * 0.52;
    for i in 0..6 {
        let fret = shape.frets[i];
        let x = string_x(i);
        if fret < 0 {
            let s = 4.0;
            let stroke = Stroke::new(1.6, MUTED);
            painter.line_segment(
                [
                    Pos2::new(x - s, marker_y - s),
                    Pos2::new(x + s, marker_y + s),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(x + s, marker_y - s),
                    Pos2::new(x - s, marker_y + s),
                ],
                stroke,
            );
        } else if fret == 0 {
            painter.circle_stroke(Pos2::new(x, marker_y), 4.2, Stroke::new(1.6, INK));
        }
    }

    let dot_r = (grid.width() / 5.0 * 0.31).clamp(7.0, 10.5);

    // Pestana.
    if let Some(barre) = shape.barre {
        if in_view(barre.fret as i32) {
            let y = fret_y_center(barre.fret as i32);
            let x1 = string_x(barre.from as usize) - dot_r * 0.15;
            let x2 = string_x(barre.to as usize) + dot_r * 0.15;
            let bar = Rect::from_min_max(
                Pos2::new(x1, y - dot_r * 0.92),
                Pos2::new(x2, y + dot_r * 0.92),
            );
            painter.rect_filled(bar, CornerRadius::same((dot_r * 0.9) as u8), INK);
        }
    }

    // Dedos (pontos).
    for i in 0..6 {
        let fret = shape.frets[i];
        if fret <= 0 || !in_view(fret as i32) {
            continue;
        }
        if let Some(barre) = shape.barre {
            if fret == barre.fret as i8 && i as u8 >= barre.from && i as u8 <= barre.to {
                continue;
            }
        }
        let center = Pos2::new(string_x(i), fret_y_center(fret as i32));
        painter.circle_filled(center, dot_r, INK);
        let finger = shape.fingers[i];
        if finger > 0 {
            painter.text(
                center,
                Align2::CENTER_CENTER,
                finger.to_string(),
                font(Weight::MonoMedium, (dot_r * 1.15).clamp(8.5, 11.0)),
                WHITE,
            );
        }
    }

    // Se a pestana estiver fora da área visível (não deve ocorrer), nada mais a fazer.
}

fn paint_empty_diagram(painter: &Painter, rect: Rect) {
    let marker_h = 25.0;
    let grid = Rect::from_min_max(
        Pos2::new(rect.left() + 20.0, rect.top() + marker_h),
        Pos2::new(rect.right() - 12.0, rect.bottom() - 6.0),
    );
    let ghost = alpha(INK, 38);
    let grid_line = alpha(INK, 28);
    for row in 0..=5 {
        let y = grid.top() + grid.height() * row as f32 / 5.0;
        painter.line_segment(
            [Pos2::new(grid.left(), y), Pos2::new(grid.right(), y)],
            Stroke::new(if row == 0 { 3.0 } else { 1.0 }, grid_line),
        );
    }
    for i in 0..6 {
        let x = grid.left() + grid.width() * i as f32 / 5.0;
        painter.line_segment(
            [Pos2::new(x, grid.top()), Pos2::new(x, grid.bottom())],
            Stroke::new(1.2, ghost),
        );
    }
    // Três pontos fantasma sugerindo onde os dedos ficarão.
    let center_x = grid.center().x;
    let center_y = grid.top() + grid.height() * 0.5;
    for (dx, dy) in [
        (-grid.width() * 0.2, -grid.height() * 0.1),
        (0.0, grid.height() * 0.1),
        (grid.width() * 0.2, -grid.height() * 0.1),
    ] {
        painter.circle_filled(Pos2::new(center_x + dx, center_y + dy), 3.2, alpha(INK, 38));
    }
}

// ---------------------------------------------------------------------------
// Mostrador de sintonia
// ---------------------------------------------------------------------------

pub struct DialState<'a> {
    pub pitch: Option<&'a PitchEstimate>,
    pub active_chord: Option<Chord>,
    pub listening: bool,
}

/// Mostrador circular de 12 semitons, com ponteiro para a nota ouvida.
pub fn tuner_dial(ui: &mut Ui, size: f32, state: DialState<'_>) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_tuner_dial(ui.painter(), rect, &state);
    response.on_hover_text(match state.pitch {
        Some(p) => format!(
            "Nota dominante: {} · {:.1} Hz · {:+.0} cents",
            crate::music::theory::midi_note_name(p.nearest_midi),
            p.frequency,
            p.cents
        ),
        None => {
            "Mostrador de sintonia: cada marcação é um semitom; o ponteiro segue a nota dominante."
                .to_string()
        }
    })
}

/// Pinta o mostrador dentro de um retângulo já reservado.
pub fn paint_tuner_dial(painter: &Painter, rect: Rect, state: &DialState<'_>) {
    let size = rect.width().min(rect.height());
    let center = rect.center();
    let radius = size * 0.5 - 2.0;

    // Corpo do mostrador.
    painter.circle_filled(center, radius, CARD_ALT);
    painter.circle_stroke(center, radius, Stroke::new(1.2, LINE));
    painter.circle_stroke(center, radius - 7.0, Stroke::new(1.0, alpha(INK, 28)));

    let chord_tones: [bool; 12] = match state.active_chord {
        Some(chord) => {
            let mut mask = [false; 12];
            for tone in chord.tones() {
                mask[tone as usize] = true;
            }
            mask
        }
        None => [false; 12],
    };
    let active_pc = state.pitch.map(|p| p.nearest_midi % 12);

    // Marcações: 60 traços (5 por semitom).
    for tick in 0..60 {
        let angle = (tick as f32 * 6.0 - 90.0).to_radians();
        let major = tick % 5 == 0;
        let pc = (tick / 5) as u8;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let outer = radius - 9.0;
        let inner = if major { outer - 8.0 } else { outer - 4.0 };
        let is_active = major && active_pc == Some(pc);
        let color = if is_active {
            SIGNAL
        } else if major && chord_tones[pc as usize] {
            TEAL_DARK
        } else if major {
            alpha(INK, 150)
        } else {
            alpha(INK, 45)
        };
        let width = if is_active {
            2.2
        } else if major {
            1.4
        } else {
            1.0
        };
        painter.line_segment(
            [center + dir * inner, center + dir * outer],
            Stroke::new(width, color),
        );
    }

    // Nomes das notas naturais.
    for pc in [0u8, 2, 4, 5, 7, 9, 11] {
        let angle = (pc as f32 * 30.0 - 90.0).to_radians();
        let pos = center + Vec2::new(angle.cos(), angle.sin()) * (radius - 27.0);
        let is_active = active_pc == Some(pc);
        let is_tone = chord_tones[pc as usize];
        let color = if is_active {
            SIGNAL
        } else if is_tone {
            TEAL_DARK
        } else {
            MUTED
        };
        painter.text(
            pos,
            Align2::CENTER_CENTER,
            pc_label(pc),
            font(
                if is_active || is_tone {
                    Weight::Bold
                } else {
                    Weight::MonoMedium
                },
                10.0,
            ),
            color,
        );
    }

    // Ponteiro.
    let (angle_deg, needle_color) = match state.pitch {
        Some(p) => {
            let fine = (p.nearest_midi % 12) as f32 + (p.cents / 100.0);
            (fine * 30.0 - 90.0, SIGNAL)
        }
        None => (9.0 * 30.0 - 90.0, alpha(INK, 95)),
    };
    let angle = angle_deg.to_radians();
    let dir = Vec2::new(angle.cos(), angle.sin());
    let hub_r = radius * 0.33;
    let tip = center + dir * (radius - 15.0);
    let base = center + dir * (hub_r - 2.0);
    painter.line_segment([base, tip], Stroke::new(3.2, needle_color));
    painter.circle_filled(tip, 3.4, needle_color);
    painter.circle_filled(tip, 1.4, WHITE);

    // Cubo central com desvio em cents ou referência A4.
    painter.circle_filled(center + Vec2::new(0.0, 1.0), hub_r, alpha(INK, 40));
    painter.circle_filled(center, hub_r, INK);
    painter.circle_stroke(center, hub_r, Stroke::new(1.2, alpha(WHITE, 60)));
    match state.pitch {
        Some(p) => {
            painter.text(
                center + Vec2::new(0.0, -5.5),
                Align2::CENTER_CENTER,
                format!("{:+.0}", p.cents),
                font(Weight::MonoMedium, radius * 0.16),
                WHITE,
            );
            painter.text(
                center + Vec2::new(0.0, 8.5),
                Align2::CENTER_CENTER,
                "cents",
                font(Weight::Mono, radius * 0.085),
                theme::MUTED_DARK,
            );
        }
        None => {
            let label = if state.listening { "—" } else { "A4" };
            painter.text(
                center + Vec2::new(0.0, -5.5),
                Align2::CENTER_CENTER,
                label,
                font(Weight::MonoMedium, radius * 0.16),
                WHITE,
            );
            painter.text(
                center + Vec2::new(0.0, 8.5),
                Align2::CENTER_CENTER,
                if state.listening {
                    "silêncio"
                } else {
                    "440 Hz"
                },
                font(Weight::Mono, radius * 0.08),
                theme::MUTED_DARK,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Cromagrama
// ---------------------------------------------------------------------------

/// Barras de energia por classe de altura. `values` devem estar entre 0 e 1.
pub fn chroma_bars(ui: &mut Ui, values: &Chroma, chord: Option<Chord>, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    paint_chroma_bars(ui.painter(), rect, values, chord);
}

/// Pinta o cromagrama dentro de um retângulo já reservado.
pub fn paint_chroma_bars(painter: &Painter, rect: Rect, values: &Chroma, chord: Option<Chord>) {
    let width = rect.width();
    let height = rect.height();
    let label_h = 17.0;
    let baseline_y = rect.bottom() - label_h - 1.0;
    let max_bar_h = (height - label_h - 5.0).max(10.0);
    let slot_w = width / 12.0;
    let bar_w = (slot_w * 0.42).clamp(8.0, 24.0);

    let mut tones = [false; 12];
    if let Some(chord) = chord {
        for tone in chord.tones() {
            tones[tone as usize] = true;
        }
    }

    // Linha de base.
    painter.line_segment(
        [
            Pos2::new(rect.left(), baseline_y + 0.5),
            Pos2::new(rect.right(), baseline_y + 0.5),
        ],
        Stroke::new(1.0, LINE_SOFT),
    );

    for i in 0..12usize {
        let value = values[i].clamp(0.0, 1.0);
        let cx = rect.left() + slot_w * (i as f32 + 0.5);
        let h = if value > 0.015 {
            3.0 + value * (max_bar_h - 3.0)
        } else {
            2.0
        };
        let is_root = chord.is_some_and(|c| c.root as usize == i);
        let is_tone = chord.is_some() && tones[i];
        let color = if is_root {
            SIGNAL
        } else if is_tone {
            TEAL
        } else if value > 0.35 {
            alpha(INK, 92)
        } else {
            INK_WELL
        };
        let bar = Rect::from_min_max(
            Pos2::new(cx - bar_w * 0.5, baseline_y + 0.5 - h),
            Pos2::new(cx + bar_w * 0.5, baseline_y + 0.5),
        );
        painter.rect_filled(
            bar,
            CornerRadius {
                nw: 3,
                ne: 3,
                sw: 2,
                se: 2,
            },
            color,
        );
        let label_color = if is_root {
            SIGNAL_DARK_TEXT
        } else if is_tone {
            TEAL_DARK
        } else {
            MUTED
        };
        let weight = if is_root || is_tone {
            Weight::SemiBold
        } else {
            Weight::Mono
        };
        painter.text(
            Pos2::new(cx, rect.bottom() - 7.0),
            Align2::CENTER_CENTER,
            SHARP_NAMES[i],
            font(weight, if SHARP_NAMES[i].len() > 1 { 10.0 } else { 11.0 }),
            label_color,
        );
    }
}

const SIGNAL_DARK_TEXT: Color32 = Color32::from_rgb(0xB8, 0x3A, 0x14);
