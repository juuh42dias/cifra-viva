//! Paleta, tipografia e estilo visual do Cifra Viva.
//!
//! Direção: rádio de bolso encontra capa de disco da MPB. Mastro em petróleo,
//! papel areia, tangerina de "no ar", mostarda de disco e verde-água de dado.

use std::sync::Arc;

use eframe::egui::text::LayoutJob;
use eframe::egui::{
    self, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin,
    Shadow, Stroke, TextFormat, Visuals,
};

// Paleta ---------------------------------------------------------------------
pub const INK: Color32 = Color32::from_rgb(0x14, 0x28, 0x2E);
pub const PETROL: Color32 = Color32::from_rgb(0x0F, 0x2D, 0x35);
pub const PETROL_SOFT: Color32 = Color32::from_rgb(0x1B, 0x43, 0x4B);
pub const PETROL_LINE: Color32 = Color32::from_rgb(0x2C, 0x55, 0x5C);

pub const PAPER: Color32 = Color32::from_rgb(0xEF, 0xE3, 0xCD);
pub const PAPER_DEEP: Color32 = Color32::from_rgb(0xE5, 0xD6, 0xBA);
pub const CARD: Color32 = Color32::from_rgb(0xFC, 0xF7, 0xEB);
pub const CARD_ALT: Color32 = Color32::from_rgb(0xF6, 0xED, 0xDB);
pub const INK_WELL: Color32 = Color32::from_rgb(0xE9, 0xDD, 0xC5);
pub const LINE: Color32 = Color32::from_rgb(0xCF, 0xBF, 0xA2);
pub const LINE_SOFT: Color32 = Color32::from_rgb(0xE3, 0xD7, 0xC0);

pub const MUTED: Color32 = Color32::from_rgb(0x68, 0x62, 0x53);
pub const MUTED_DARK: Color32 = Color32::from_rgb(0xA9, 0xBA, 0xB7);

pub const SIGNAL: Color32 = Color32::from_rgb(0xEA, 0x57, 0x2A);
pub const SIGNAL_DARK: Color32 = Color32::from_rgb(0xC7, 0x43, 0x1B);
pub const SIGNAL_SOFT: Color32 = Color32::from_rgb(0xFB, 0xDF, 0xCF);
pub const SUN: Color32 = Color32::from_rgb(0xF1, 0xB5, 0x42);
pub const SUN_DARK: Color32 = Color32::from_rgb(0xB9, 0x7E, 0x15);
pub const SUN_SOFT: Color32 = Color32::from_rgb(0xFA, 0xE8, 0xBD);
pub const TEAL: Color32 = Color32::from_rgb(0x2D, 0x7C, 0x6E);
pub const TEAL_DARK: Color32 = Color32::from_rgb(0x1F, 0x5D, 0x53);
pub const TEAL_SOFT: Color32 = Color32::from_rgb(0xD9, 0xE9, 0xE2);

pub const WHITE: Color32 = Color32::from_rgb(0xFF, 0xFD, 0xF7);
pub const DANGER: Color32 = Color32::from_rgb(0xB3, 0x3A, 0x2A);

/// Fundo do papel com uma variação sutil de tom (sem gradientes chamativos).
pub fn paper_bg() -> Color32 {
    PAPER
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
    Display,
    Mono,
    MonoMedium,
}

impl Weight {
    pub fn family(self) -> FontFamily {
        match self {
            Weight::Regular => FontFamily::Proportional,
            Weight::Medium => FontFamily::Name("medium".into()),
            Weight::SemiBold => FontFamily::Name("semibold".into()),
            Weight::Bold => FontFamily::Name("bold".into()),
            Weight::Display => FontFamily::Name("display".into()),
            Weight::Mono => FontFamily::Monospace,
            Weight::MonoMedium => FontFamily::Name("mono_medium".into()),
        }
    }

    pub fn font(self, size: f32) -> FontId {
        FontId::new(size, self.family())
    }
}

pub fn font(weight: Weight, size: f32) -> FontId {
    weight.font(size)
}

pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}

pub fn setup_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let fallback_prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let fallback_mono = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        "archivo_regular",
        include_bytes!("../assets/fonts/Archivo-Regular.ttf"),
    );
    add(
        "archivo_medium",
        include_bytes!("../assets/fonts/Archivo-Medium.ttf"),
    );
    add(
        "archivo_semibold",
        include_bytes!("../assets/fonts/Archivo-SemiBold.ttf"),
    );
    add(
        "archivo_bold",
        include_bytes!("../assets/fonts/Archivo-Bold.ttf"),
    );
    add(
        "archivo_black",
        include_bytes!("../assets/fonts/ArchivoBlack-Regular.ttf"),
    );
    add(
        "dm_mono_regular",
        include_bytes!("../assets/fonts/DMMono-Regular.ttf"),
    );
    add(
        "dm_mono_medium",
        include_bytes!("../assets/fonts/DMMono-Medium.ttf"),
    );

    let with_fallback = |primary: &[&str], fallback: &[String]| -> Vec<String> {
        let mut list: Vec<String> = primary.iter().map(|s| s.to_string()).collect();
        list.extend(fallback.iter().cloned());
        list
    };

    fonts.families.insert(
        FontFamily::Proportional,
        with_fallback(
            &["archivo_regular", "archivo_medium", "archivo_semibold"],
            &fallback_prop,
        ),
    );
    fonts.families.insert(
        FontFamily::Name("medium".into()),
        with_fallback(
            &["archivo_medium", "archivo_semibold", "archivo_regular"],
            &fallback_prop,
        ),
    );
    fonts.families.insert(
        FontFamily::Name("semibold".into()),
        with_fallback(
            &["archivo_semibold", "archivo_bold", "archivo_regular"],
            &fallback_prop,
        ),
    );
    fonts.families.insert(
        FontFamily::Name("bold".into()),
        with_fallback(
            &["archivo_bold", "archivo_semibold", "archivo_regular"],
            &fallback_prop,
        ),
    );
    fonts.families.insert(
        FontFamily::Name("display".into()),
        with_fallback(&["archivo_black", "archivo_bold"], &fallback_prop),
    );
    fonts.families.insert(
        FontFamily::Name("mono_medium".into()),
        with_fallback(&["dm_mono_medium", "dm_mono_regular"], &fallback_mono),
    );
    fonts.families.insert(
        FontFamily::Monospace,
        with_fallback(&["dm_mono_regular", "dm_mono_medium"], &fallback_mono),
    );
    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &Context) {
    let mut style = (*ctx.style()).clone();

    let mut visuals = Visuals::light();
    visuals.override_text_color = Some(INK);
    visuals.panel_fill = PAPER;
    visuals.window_fill = CARD;
    visuals.window_stroke = Stroke::new(1.0, LINE);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.window_shadow = Shadow {
        offset: [0, 8],
        blur: 28,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(10, 30, 36, 46),
    };
    visuals.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 20,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(10, 30, 36, 40),
    };
    visuals.faint_bg_color = CARD_ALT;
    visuals.extreme_bg_color = CARD_ALT;
    visuals.code_bg_color = CARD_ALT;
    visuals.selection.bg_fill = SUN;
    visuals.selection.stroke = Stroke::new(1.0, INK);
    visuals.hyperlink_color = TEAL_DARK;
    visuals.text_cursor.stroke = Stroke::new(2.0, SIGNAL);
    visuals.warn_fg_color = SUN_DARK;
    visuals.error_fg_color = DANGER;
    visuals.disabled_alpha = 0.45;

    let radius = CornerRadius::same(8);
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.weak_bg_fill = CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE_SOFT);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
    visuals.widgets.noninteractive.corner_radius = radius;

    visuals.widgets.inactive.bg_fill = CARD;
    visuals.widgets.inactive.weak_bg_fill = CARD;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.2, INK);
    visuals.widgets.inactive.corner_radius = radius;

    visuals.widgets.hovered.bg_fill = CARD_ALT;
    visuals.widgets.hovered.weak_bg_fill = CARD_ALT;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, INK);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.2, INK);
    visuals.widgets.hovered.corner_radius = radius;

    visuals.widgets.active.bg_fill = SUN_SOFT;
    visuals.widgets.active.weak_bg_fill = SUN_SOFT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, INK);
    visuals.widgets.active.fg_stroke = Stroke::new(1.2, INK);
    visuals.widgets.active.corner_radius = radius;

    visuals.widgets.open.bg_fill = CARD_ALT;
    visuals.widgets.open.weak_bg_fill = CARD_ALT;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, INK);
    visuals.widgets.open.fg_stroke = Stroke::new(1.2, INK);
    visuals.widgets.open.corner_radius = radius;

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.interact_size = egui::vec2(40.0, 36.0);
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.window_margin = Margin::same(0);
    style.spacing.combo_width = 180.0;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.bar_inner_margin = 4.0;
    style.spacing.scroll.bar_outer_margin = 2.0;

    use egui::{FontFamily, TextStyle};
    style
        .text_styles
        .insert(TextStyle::Body, Weight::Regular.font(14.0));
    style
        .text_styles
        .insert(TextStyle::Button, Weight::Bold.font(14.0));
    style
        .text_styles
        .insert(TextStyle::Small, Weight::Regular.font(11.0));
    style
        .text_styles
        .insert(TextStyle::Heading, Weight::Bold.font(20.0));
    style
        .text_styles
        .insert(TextStyle::Monospace, Weight::Mono.font(13.0));
    let _ = FontFamily::Proportional;

    ctx.set_style(style);
}

/// Layout com espaçamento entre letras (para rótulos técnicos e marca).
pub fn tracked_job(text: &str, font_id: FontId, color: Color32, spacing: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    job.append(
        text,
        0.0,
        TextFormat {
            font_id,
            color,
            extra_letter_spacing: spacing,
            ..Default::default()
        },
    );
    job
}

pub fn layout_job(ui: &egui::Ui, job: LayoutJob) -> Arc<egui::Galley> {
    ui.fonts(|f| f.layout_job(job))
}

/// Texto com tracking desenhado manualmente, alinhado por `align`.
pub fn paint_tracked(
    painter: &egui::Painter,
    pos: egui::Pos2,
    align: egui::Align2,
    text: &str,
    font_id: FontId,
    color: Color32,
    spacing: f32,
) -> egui::Rect {
    let galley = painter.layout_job(tracked_job(text, font_id, color, spacing));
    let size = galley.size();
    let top_left = pos - size * align.to_sign();
    let rect = egui::Rect::from_min_size(top_left, size);
    painter.galley(top_left, galley, color);
    rect
}

/// Mede a largura de um texto com uma fonte específica.
pub fn measure(ui: &egui::Ui, text: &str, font_id: FontId) -> f32 {
    ui.fonts(|f| {
        f.layout_no_wrap(text.to_string(), font_id, Color32::WHITE)
            .size()
            .x
    })
}

/// Encurta um texto com reticências para caber em `max_width`.
pub fn truncate(ui: &egui::Ui, text: &str, font_id: FontId, max_width: f32) -> String {
    if measure(ui, text, font_id.clone()) <= max_width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        if measure(ui, &candidate, font_id.clone()) <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut out: String = chars[..lo].iter().collect();
    out.push('…');
    out
}

/// Sombra curta e discreta para os cartões de papel.
pub fn card_shadow() -> Shadow {
    Shadow {
        offset: [0, 2],
        blur: 8,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(45, 36, 18, 22),
    }
}

pub fn card_frame(radius: u8, padding: f32) -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::same(padding.round() as i8))
        .shadow(card_shadow())
}

pub fn flat_frame(fill: Color32, radius: u8, padding: f32) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::same(padding.round() as i8))
}
