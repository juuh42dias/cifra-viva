//! Tablatura de seis cordas desenhada em DM Mono, alinhada por colunas de acorde.

use eframe::egui::{
    Align2, Color32, CornerRadius, Pos2, Rect, ScrollArea, Sense, Stroke, Ui, Vec2,
};

use crate::music::chord::Chord;
use crate::music::tab::{chunk_columns, make_columns, TabColumn, TAB_COL_INNER};
use crate::music::theory::STRING_LABELS_TOP_DOWN;
use crate::theme::{
    self, alpha, font, Weight, CARD, INK, MUTED, SIGNAL, SIGNAL_DARK, SUN_SOFT, TEAL_DARK,
};
use crate::timeline::Timeline;

const TAB_FONT_SIZE: f32 = 14.5;
const ROW_H: f32 = 19.5;
const SLOT_GAP: f32 = 11.0;
const MAX_COLS: usize = 12;
const LABEL_W: f32 = 19.0;

/// Corpo rolável da tablatura (a linha do tempo não pode estar vazia).
pub fn tablature_view(
    ui: &mut Ui,
    timeline: &Timeline,
    active: Option<Chord>,
    stick_to_bottom: bool,
    max_height: f32,
) -> usize {
    let cols = make_columns(&timeline.chords());
    let mut groups_drawn = 0usize;
    let group_h = 27.0 + ROW_H * 6.0 + 16.0 + 4.0;
    ScrollArea::vertical()
        .id_salt("tab_scroll")
        .auto_shrink([false, false])
        .max_height(max_height.max(40.0))
        .stick_to_bottom(stick_to_bottom)
        .show(ui, |ui| {
            let width = ui.available_width().max(280.0);
            let char_w = theme::measure(ui, "000000", font(Weight::Mono, TAB_FONT_SIZE)) / 6.0;
            let inner_w = char_w * TAB_COL_INNER as f32;
            let slot_w = inner_w + SLOT_GAP;
            let max_cols = (((width - LABEL_W - 6.0) / slot_w).floor() as usize).clamp(1, MAX_COLS);
            let groups = chunk_columns(&cols, max_cols);
            groups_drawn = groups.len();
            // Com poucos sistemas, respira um pouco antes de encostar no topo.
            let content_h = groups.len() as f32 * group_h + 12.0;
            if content_h < max_height && groups.len() <= 2 {
                ui.add_space(((max_height - content_h) * 0.34).max(0.0));
            }
            for group in groups {
                paint_group(ui, group, active, char_w, inner_w, slot_w);
                ui.add_space(4.0);
            }
            ui.add_space(6.0);
        });
    groups_drawn
}

/// "Percurso" da música: cada mudança de acorde é uma estação numa linha,
/// como as marcações de um mostrador de rádio. Mostra até 12 estações recentes.
pub fn route_strip(ui: &mut Ui, timeline: &Timeline, active: Option<Chord>, width: f32) {
    let height = 82.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    let events = &timeline.events;
    if events.is_empty() {
        return;
    }
    let font_small = font(Weight::MonoMedium, 10.5);
    theme::paint_tracked(
        painter,
        Pos2::new(rect.left(), rect.top() + 8.0),
        Align2::LEFT_CENTER,
        "PERCURSO",
        font(Weight::MonoMedium, 10.0),
        MUTED,
        1.0,
    );
    let total_s = timeline.total_duration_ms() as f32 / 1000.0;
    let right_text = format!(
        "{} mudança{} · {} s",
        events.len(),
        if events.len() == 1 { "" } else { "s" },
        format!("{total_s:.1}").replace('.', ",")
    );
    painter.text(
        Pos2::new(rect.right(), rect.top() + 8.0),
        Align2::RIGHT_CENTER,
        right_text,
        font_small,
        MUTED,
    );

    let shown = events.len().min(12);
    let slice = &events[events.len() - shown..];
    let left_x = rect.left() + 18.0;
    let right_x = rect.right() - 18.0;
    let line_y = rect.top() + 42.0;
    painter.line_segment(
        [Pos2::new(left_x, line_y), Pos2::new(right_x, line_y)],
        Stroke::new(1.5, alpha(INK, 80)),
    );
    // Pequenos traços de escala entre as estações, como marcações de sintonia.
    for i in 0..=24 {
        let x = left_x + (right_x - left_x) * i as f32 / 24.0;
        let h = if i % 4 == 0 { 4.0 } else { 2.0 };
        painter.line_segment(
            [Pos2::new(x, line_y + 10.0), Pos2::new(x, line_y + 10.0 + h)],
            Stroke::new(1.0, alpha(INK, 38)),
        );
    }
    for (i, event) in slice.iter().enumerate() {
        let x = if shown == 1 {
            rect.center().x
        } else {
            left_x + (right_x - left_x) * i as f32 / (shown - 1) as f32
        };
        let is_active = active == Some(event.chord);
        let center = Pos2::new(x, line_y);
        if is_active {
            painter.circle_filled(center, 11.0, SUN_SOFT);
        }
        painter.circle_filled(center, 5.2, if is_active { SIGNAL } else { CARD });
        painter.circle_stroke(
            center,
            5.2,
            Stroke::new(1.8, if is_active { SIGNAL } else { INK }),
        );
        let label_x = x.clamp(rect.left() + 24.0, rect.right() - 24.0);
        painter.text(
            Pos2::new(label_x, line_y + 24.0),
            Align2::CENTER_CENTER,
            event.chord.symbol(),
            font(Weight::Bold, 12.5),
            if is_active { SIGNAL_DARK } else { INK },
        );
    }
    // Se houver mais de 12 mudanças, indica que o percurso continua antes da primeira estação.
    if events.len() > shown {
        painter.text(
            Pos2::new(rect.left(), line_y),
            Align2::LEFT_CENTER,
            "…",
            font(Weight::Bold, 13.0),
            MUTED,
        );
    }
}

fn paint_group(
    ui: &mut Ui,
    group: &[TabColumn],
    active: Option<Chord>,
    char_w: f32,
    inner_w: f32,
    slot_w: f32,
) {
    let width = ui
        .available_width()
        .max(LABEL_W + group.len() as f32 * slot_w + 4.0);
    let header_h = 27.0;
    let rows_h = ROW_H * 6.0;
    let group_h = header_h + rows_h + 16.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, group_h), Sense::hover());
    let painter = ui.painter();
    let cols_start = rect.left() + LABEL_W;
    let rows_top = rect.top() + header_h;

    // Destaque das colunas cujo acorde está soando agora.
    for (idx, col) in group.iter().enumerate() {
        if active == Some(col.chord) {
            let x1 = cols_start + idx as f32 * slot_w + 2.5;
            let x2 = cols_start + (idx + 1) as f32 * slot_w - 2.5;
            let bg = Rect::from_min_max(
                Pos2::new(x1, rect.top() + 3.0),
                Pos2::new(x2, rows_top + rows_h + 4.0),
            );
            painter.rect_filled(bg, CornerRadius::same(7), SUN_SOFT);
        }
    }

    // Nomes dos acordes.
    for (ci, col) in group.iter().enumerate() {
        let center_x = cols_start + ci as f32 * slot_w + SLOT_GAP * 0.5 + inner_w * 0.5;
        let is_active = active == Some(col.chord);
        let color = if is_active { SIGNAL_DARK } else { INK };
        painter.text(
            Pos2::new(center_x, rect.top() + 11.0),
            Align2::CENTER_CENTER,
            &col.symbol,
            font(Weight::Bold, 14.0),
            color,
        );
        if is_active {
            let line_y = rect.top() + 22.5;
            painter.line_segment(
                [
                    Pos2::new(center_x - inner_w * 0.28, line_y),
                    Pos2::new(center_x + inner_w * 0.28, line_y),
                ],
                Stroke::new(2.0, SIGNAL_DARK),
            );
        }
    }

    // Réguas verticais (um "|" em cada fronteira de coluna).
    let line_top = rows_top - 2.0;
    let line_bottom = rows_top + rows_h + 1.0;
    for boundary in 0..=group.len() {
        let x = cols_start + boundary as f32 * slot_w;
        painter.line_segment(
            [Pos2::new(x, line_top), Pos2::new(x, line_bottom)],
            Stroke::new(1.2, alpha(INK, 120)),
        );
    }

    let dash_font = font(Weight::Mono, TAB_FONT_SIZE);
    let digit_font = font(Weight::MonoMedium, TAB_FONT_SIZE);
    let dash_color: Color32 = alpha(INK, 70);

    for (si, label) in STRING_LABELS_TOP_DOWN.iter().enumerate() {
        let row_center_y = rows_top + si as f32 * ROW_H + ROW_H * 0.5;
        painter.text(
            Pos2::new(rect.left() + 2.0, row_center_y),
            Align2::LEFT_CENTER,
            *label,
            font(Weight::MonoMedium, 11.5),
            MUTED,
        );
        for (ci, col) in group.iter().enumerate() {
            let cell_x = cols_start + ci as f32 * slot_w + SLOT_GAP * 0.5;
            let fret = col.frets[si];
            // Traços de fundo.
            let dashes = "-".repeat(TAB_COL_INNER);
            painter.text(
                Pos2::new(cell_x, row_center_y),
                Align2::LEFT_CENTER,
                &dashes,
                dash_font.clone(),
                dash_color,
            );
            // Casa por cima, centralizada na célula.
            if fret >= 0 {
                let text = fret.to_string();
                let len = text.chars().count();
                let pad = TAB_COL_INNER.saturating_sub(len) / 2;
                let digit_x = cell_x + pad as f32 * char_w;
                let color = if active == Some(col.chord) {
                    TEAL_DARK
                } else {
                    INK
                };
                painter.text(
                    Pos2::new(digit_x, row_center_y),
                    Align2::LEFT_CENTER,
                    &text,
                    digit_font.clone(),
                    color,
                );
            }
        }
    }
}
