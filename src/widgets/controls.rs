//! Controles desenhados sob medida: botões com ícone, campo de busca e chips.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, Frame, Id, Key, Margin, Pos2, Rect, Response,
    Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2, WidgetInfo, WidgetType,
};

use super::icons::{paint_icon, Icon};
use crate::theme::{
    self, alpha, font, Weight, CARD, CARD_ALT, DANGER, INK, LINE, MUTED, PAPER, SIGNAL,
    SIGNAL_DARK, SIGNAL_SOFT, SUN, SUN_SOFT, WHITE,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Tangerina "no ar": ação principal do mastro.
    Primary,
    /// Papel claro sobre o mastro escuro: parar escuta.
    HeaderLight,
    /// Tinta petróleo: ação principal de um cartão.
    Dark,
    /// Contorno fino sobre cartão.
    Secondary,
    /// Sem fundo, para ações terciárias.
    Ghost,
    /// Ação destrutiva discreta.
    DangerGhost,
    /// Mostarda, para o exemplo.
    Sun,
    /// Ícone claro sem fundo sobre o mastro escuro.
    HeaderGhost,
}

pub struct ActionButton<'a> {
    label: &'a str,
    icon: Option<Icon>,
    style: ButtonStyle,
    height: f32,
    padding: f32,
    min_width: f32,
    enabled: bool,
    tooltip: Option<&'a str>,
    font_size: f32,
}

impl<'a> ActionButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            style: ButtonStyle::Secondary,
            height: 38.0,
            padding: 15.0,
            min_width: 0.0,
            enabled: true,
            tooltip: None,
            font_size: 14.0,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = style;
        self
    }

    pub fn height(mut self, h: f32) -> Self {
        self.height = h;
        self
    }

    pub fn padding(mut self, p: f32) -> Self {
        self.padding = p;
        self
    }

    pub fn min_width(mut self, w: f32) -> Self {
        self.min_width = w;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn tooltip(mut self, text: &'a str) -> Self {
        self.tooltip = Some(text);
        self
    }

    pub fn compact(mut self) -> Self {
        self.height = 30.0;
        self.padding = 9.0;
        self.font_size = 12.5;
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let font_id = font(Weight::Bold, self.font_size);
        let text_w = theme::measure(ui, self.label, font_id.clone());
        let icon_w = if self.icon.is_some() { 17.0 } else { 0.0 };
        let gap = if self.icon.is_some() { 8.0 } else { 0.0 };
        let width = (text_w + icon_w + gap + self.padding * 2.0).max(self.min_width);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, self.height), Sense::click());
        let response = if self.enabled {
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        };
        let response = if let Some(tip) = self.tooltip {
            response.on_hover_text(tip)
        } else {
            response
        };

        let hovered = self.enabled && response.hovered();
        let pressed = self.enabled && response.is_pointer_button_down_on();
        let focused = response.has_focus();
        let radius = CornerRadius::same((self.height * 0.26).clamp(7.0, 11.0) as u8);

        let (fill, fill_hover, fill_press, border, text_color, icon_color, shadow) =
            match self.style {
                ButtonStyle::Primary => (
                    SIGNAL,
                    Color32::from_rgb(0xF2, 0x6B, 0x41),
                    SIGNAL_DARK,
                    None,
                    WHITE,
                    WHITE,
                    true,
                ),
                ButtonStyle::HeaderLight => (PAPER, WHITE, SUN_SOFT, None, INK, SIGNAL, false),
                ButtonStyle::Dark => (
                    INK,
                    theme::PETROL_SOFT,
                    theme::PETROL,
                    None,
                    WHITE,
                    WHITE,
                    true,
                ),
                ButtonStyle::Secondary => (CARD, CARD_ALT, SUN_SOFT, Some(LINE), INK, INK, false),
                ButtonStyle::Ghost => (
                    Color32::TRANSPARENT,
                    CARD_ALT,
                    SUN_SOFT,
                    None,
                    MUTED,
                    MUTED,
                    false,
                ),
                ButtonStyle::DangerGhost => (
                    Color32::TRANSPARENT,
                    SIGNAL_SOFT,
                    SIGNAL_SOFT,
                    None,
                    DANGER,
                    DANGER,
                    false,
                ),
                ButtonStyle::Sun => (
                    SUN,
                    Color32::from_rgb(0xF6, 0xC4, 0x5C),
                    Color32::from_rgb(0xDD, 0x9E, 0x2E),
                    None,
                    INK,
                    INK,
                    false,
                ),
                ButtonStyle::HeaderGhost => (
                    Color32::TRANSPARENT,
                    theme::PETROL_SOFT,
                    theme::PETROL,
                    Some(theme::PETROL_LINE),
                    theme::MUTED_DARK,
                    WHITE,
                    false,
                ),
            };

        let mut bg = if hovered { fill_hover } else { fill };
        if pressed {
            bg = fill_press;
        }
        if !self.enabled {
            bg = match self.style {
                ButtonStyle::Ghost | ButtonStyle::DangerGhost | ButtonStyle::HeaderGhost => {
                    Color32::TRANSPARENT
                }
                ButtonStyle::Primary
                | ButtonStyle::HeaderLight
                | ButtonStyle::Dark
                | ButtonStyle::Sun => theme::alpha(fill, 70),
                ButtonStyle::Secondary => CARD_ALT,
            };
        }
        let fg = if self.enabled {
            text_color
        } else {
            alpha(text_color, 130)
        };
        let icon_fg = if self.enabled {
            icon_color
        } else {
            alpha(icon_color, 120)
        };

        let painter = ui.painter().clone();
        if shadow && hovered {
            painter.rect_filled(rect.translate(Vec2::new(0.0, 4.0)), radius, alpha(INK, 34));
        }
        if self.style == ButtonStyle::Primary && pressed {
            // Afunda 1 px ao pressionar, mantendo o rótulo no lugar.
            painter.rect_filled(rect.translate(Vec2::new(0.0, 1.0)), radius, bg);
        } else if bg != Color32::TRANSPARENT {
            painter.rect_filled(rect, radius, bg);
        }
        if let Some(border) = border {
            let stroke_color = if hovered && self.enabled { INK } else { border };
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, stroke_color),
                StrokeKind::Inside,
            );
        }
        if focused {
            let ring = if matches!(self.style, ButtonStyle::Primary | ButtonStyle::Sun) {
                INK
            } else {
                SIGNAL
            };
            painter.rect_stroke(
                rect.expand(3.0),
                CornerRadius::same((radius.nw as f32 + 3.0) as u8),
                Stroke::new(2.0, ring),
                StrokeKind::Outside,
            );
        }

        // Conteúdo centralizado.
        let content_w = icon_w + gap + text_w;
        let start_x = rect.center().x - content_w * 0.5;
        if let Some(icon) = self.icon {
            let icon_rect = Rect::from_center_size(
                Pos2::new(start_x + icon_w * 0.5, rect.center().y),
                Vec2::splat(17.0),
            );
            paint_icon(&painter, icon, icon_rect, icon_fg, 1.9);
        }
        painter.text(
            Pos2::new(start_x + icon_w + gap, rect.center().y),
            Align2::LEFT_CENTER,
            self.label,
            font_id,
            fg,
        );

        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, self.enabled, self.label));
        response
    }
}

pub struct SearchInputResult {
    pub response: Response,
    pub submitted: bool,
    pub cleared: bool,
}

/// Campo de busca com ícone de lupa e botão de limpar.
pub fn search_input(
    ui: &mut Ui,
    id_salt: &str,
    value: &mut String,
    hint: &str,
    width: f32,
) -> SearchInputResult {
    let edit_id = Id::new((id_salt, "text"));
    let focused_before = ui.memory(|m| m.has_focus(edit_id));
    let border = if focused_before { INK } else { LINE };
    let frame = Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(if focused_before { 1.6 } else { 1.0 }, border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 8));
    let mut submitted = false;
    let mut cleared = false;
    let mut edit_response: Option<Response> = None;
    let inner = frame.show(ui, |ui| {
        ui.set_width((width - 24.0).max(40.0));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
            paint_icon(ui.painter(), Icon::Search, icon_rect, MUTED, 1.9);
            let clear_w = if value.is_empty() { 0.0 } else { 24.0 };
            let edit_w =
                (width - 24.0 - 18.0 - 8.0 - clear_w - if value.is_empty() { 0.0 } else { 4.0 })
                    .max(40.0);
            let edit = TextEdit::singleline(value)
                .id(edit_id)
                .frame(false)
                .font(font(Weight::Regular, 15.0))
                .text_color(INK)
                .hint_text(
                    egui::RichText::new(hint)
                        .color(MUTED)
                        .font(font(Weight::Regular, 15.0)),
                )
                .desired_width(edit_w)
                .margin(Margin::symmetric(0, 3));
            let resp = ui.add(edit);
            if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                submitted = true;
            }
            if resp.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                submitted = true;
            }
            edit_response = Some(resp);
            if !value.is_empty() {
                let (clear_rect, clear_resp) =
                    ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                let hr = clear_resp.on_hover_cursor(CursorIcon::PointingHand);
                let color = if hr.hovered() { INK } else { MUTED };
                if hr.hovered() {
                    ui.painter()
                        .circle_filled(clear_rect.center(), 11.0, CARD_ALT);
                }
                paint_icon(
                    ui.painter(),
                    Icon::Close,
                    clear_rect.shrink(5.0),
                    color,
                    2.0,
                );
                if hr.clicked() {
                    value.clear();
                    cleared = true;
                }
                hr.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Limpar busca"));
            }
        });
    });

    let outer = inner.response.rect;
    if ui.memory(|m| m.has_focus(edit_id)) {
        ui.painter().rect_stroke(
            outer.expand(2.5),
            CornerRadius::same(12),
            Stroke::new(2.0, alpha(SIGNAL, 200)),
            StrokeKind::Outside,
        );
    }
    let response = edit_response.unwrap_or(inner.response);
    SearchInputResult {
        response,
        submitted,
        cleared,
    }
}

/// Chip clicável em formato de pílula, para sugestões e exemplos.
pub fn chip(ui: &mut Ui, label: &str, tone: ChipTone) -> Response {
    let font_id = font(Weight::SemiBold, 12.5);
    let text_w = theme::measure(ui, label, font_id.clone());
    let width = text_w + 24.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let (bg, hover_bg, border, text): (Color32, Color32, Option<Color32>, Color32) = match tone {
        ChipTone::Neutral => (CARD, CARD_ALT, Some(LINE), INK),
        ChipTone::Accent => (SUN_SOFT, SUN, None, INK),
        ChipTone::Dark => (theme::PETROL_SOFT, theme::PETROL_LINE, None, WHITE),
    };
    let painter = ui.painter();
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.5),
            CornerRadius::same(17),
            Stroke::new(2.0, SIGNAL),
            StrokeKind::Outside,
        );
    }
    painter.rect_filled(
        rect,
        CornerRadius::same(15),
        if response.hovered() { hover_bg } else { bg },
    );
    if let Some(border) = border {
        painter.rect_stroke(
            rect,
            CornerRadius::same(15),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
    }
    painter.text(rect.center(), Align2::CENTER_CENTER, label, font_id, text);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
    response
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipTone {
    Neutral,
    Accent,
    Dark,
}

/// Pequeno marcador de status com ponto colorido.
pub fn draw_status_dot(
    painter: &egui::Painter,
    center: Pos2,
    color: Color32,
    halo: f32,
    halo_alpha: u8,
) {
    if halo > 0.0 {
        painter.circle_filled(center, 7.0 + halo * 5.0, alpha(color, halo_alpha));
    }
    painter.circle_filled(center, 4.2, color);
}
