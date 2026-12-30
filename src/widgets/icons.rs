//! Ícones vetoriais desenhados com o painter (traço consistente, sem emojis).

use eframe::egui::{
    self, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Mic,
    Stop,
    Search,
    Waveform,
    Copy,
    Download,
    Trash,
    Close,
    Check,
    Refresh,
    ChevronDown,
    ChevronRight,
    Music,
    Alert,
    External,
    Clock,
    Info,
    Play,
    Sliders,
}

struct Map {
    origin: Pos2,
    scale: f32,
}

impl Map {
    fn new(rect: Rect) -> Self {
        let side = rect.width().min(rect.height());
        let origin = rect.center() - Vec2::splat(side * 0.5);
        Self {
            origin,
            scale: side / 24.0,
        }
    }

    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.origin + Vec2::new(x, y) * self.scale
    }

    fn s(&self, v: f32) -> f32 {
        v * self.scale
    }
}

fn arc_points(
    m: &Map,
    cx: f32,
    cy: f32,
    r: f32,
    start_deg: f32,
    end_deg: f32,
    steps: usize,
) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = (start_deg + (end_deg - start_deg) * t).to_radians();
        pts.push(m.p(cx + r * a.cos(), cy + r * a.sin()));
    }
    pts
}

fn line(painter: &Painter, m: &Map, x1: f32, y1: f32, x2: f32, y2: f32, stroke: Stroke) {
    painter.line_segment([m.p(x1, y1), m.p(x2, y2)], stroke);
}

fn polyline(painter: &Painter, pts: Vec<Pos2>, stroke: Stroke) {
    painter.add(Shape::line(pts, stroke));
}

#[allow(clippy::too_many_arguments)]
fn rounded_rect(
    painter: &Painter,
    m: &Map,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    r: f32,
    stroke: Stroke,
    fill: Option<Color32>,
) {
    let rect = Rect::from_min_max(m.p(x1, y1), m.p(x2, y2));
    let radius = CornerRadius::same(m.s(r).clamp(0.0, 255.0) as u8);
    if let Some(fill) = fill {
        painter.rect_filled(rect, radius, fill);
    }
    painter.rect_stroke(rect, radius, stroke, StrokeKind::Middle);
}

/// Desenha um ícone dentro de `rect` (quadrado recomendado).
pub fn paint_icon(painter: &Painter, icon: Icon, rect: Rect, color: Color32, width: f32) {
    let m = Map::new(rect);
    let stroke = Stroke::new(m.s(width.max(1.5)), color);
    let thin = Stroke::new(m.s(width * 0.82), color);
    match icon {
        Icon::Mic => {
            rounded_rect(painter, &m, 9.0, 2.5, 15.0, 13.5, 3.0, stroke, None);
            polyline(
                painter,
                arc_points(&m, 12.0, 12.0, 7.0, 0.0, 180.0, 18),
                stroke,
            );
            line(painter, &m, 12.0, 19.0, 12.0, 22.0, stroke);
            line(painter, &m, 8.0, 22.0, 16.0, 22.0, stroke);
        }
        Icon::Stop => {
            rounded_rect(painter, &m, 5.5, 5.5, 18.5, 18.5, 2.4, stroke, Some(color));
        }
        Icon::Search => {
            painter.circle_stroke(m.p(10.8, 10.8), m.s(6.6), stroke);
            line(painter, &m, 15.6, 15.6, 21.0, 21.0, stroke);
        }
        Icon::Waveform => {
            line(painter, &m, 3.0, 10.0, 3.0, 14.0, stroke);
            line(painter, &m, 7.0, 6.5, 7.0, 17.5, stroke);
            line(painter, &m, 11.0, 2.5, 11.0, 21.5, stroke);
            line(painter, &m, 15.0, 7.5, 15.0, 16.5, stroke);
            line(painter, &m, 19.0, 9.5, 19.0, 14.5, stroke);
            line(painter, &m, 22.0, 11.0, 22.0, 13.0, thin);
        }
        Icon::Copy => {
            rounded_rect(painter, &m, 8.5, 8.5, 20.5, 21.0, 2.6, stroke, None);
            polyline(
                painter,
                vec![
                    m.p(15.5, 8.5),
                    m.p(15.5, 5.6),
                    m.p(13.6, 3.5),
                    m.p(5.4, 3.5),
                    m.p(3.5, 5.6),
                    m.p(3.5, 15.6),
                    m.p(8.5, 15.6),
                ],
                stroke,
            );
        }
        Icon::Download => {
            line(painter, &m, 12.0, 3.0, 12.0, 15.0, stroke);
            polyline(
                painter,
                vec![m.p(7.5, 10.8), m.p(12.0, 15.3), m.p(16.5, 10.8)],
                stroke,
            );
            polyline(
                painter,
                vec![
                    m.p(4.0, 16.5),
                    m.p(4.0, 20.5),
                    m.p(20.0, 20.5),
                    m.p(20.0, 16.5),
                ],
                stroke,
            );
        }
        Icon::Trash => {
            line(painter, &m, 4.0, 6.5, 20.0, 6.5, stroke);
            polyline(
                painter,
                vec![m.p(9.0, 6.5), m.p(9.4, 3.8), m.p(14.6, 3.8), m.p(15.0, 6.5)],
                stroke,
            );
            polyline(
                painter,
                vec![
                    m.p(6.2, 6.5),
                    m.p(7.2, 20.5),
                    m.p(16.8, 20.5),
                    m.p(17.8, 6.5),
                ],
                stroke,
            );
            line(painter, &m, 10.0, 10.5, 10.4, 17.0, thin);
            line(painter, &m, 14.0, 10.5, 13.6, 17.0, thin);
        }
        Icon::Close => {
            line(painter, &m, 6.0, 6.0, 18.0, 18.0, stroke);
            line(painter, &m, 18.0, 6.0, 6.0, 18.0, stroke);
        }
        Icon::Check => {
            polyline(
                painter,
                vec![m.p(4.5, 12.5), m.p(9.8, 17.6), m.p(19.5, 6.8)],
                stroke,
            );
        }
        Icon::Refresh => {
            polyline(
                painter,
                arc_points(&m, 12.0, 12.5, 7.8, -55.0, 235.0, 24),
                stroke,
            );
            polyline(
                painter,
                vec![m.p(15.5, 2.8), m.p(18.5, 7.2), m.p(13.5, 8.2)],
                stroke,
            );
        }
        Icon::ChevronDown => {
            polyline(
                painter,
                vec![m.p(5.5, 9.0), m.p(12.0, 15.8), m.p(18.5, 9.0)],
                stroke,
            );
        }
        Icon::ChevronRight => {
            polyline(
                painter,
                vec![m.p(9.0, 5.5), m.p(15.8, 12.0), m.p(9.0, 18.5)],
                stroke,
            );
        }
        Icon::Music => {
            line(painter, &m, 9.0, 17.5, 9.0, 5.0, stroke);
            line(painter, &m, 9.0, 5.0, 19.0, 3.0, stroke);
            line(painter, &m, 19.0, 3.0, 19.0, 15.0, stroke);
            painter.circle_filled(m.p(6.2, 18.0), m.s(2.9), color);
            painter.circle_filled(m.p(16.2, 15.6), m.s(2.9), color);
        }
        Icon::Alert => {
            polyline(
                painter,
                vec![
                    m.p(12.0, 3.5),
                    m.p(21.5, 20.0),
                    m.p(2.5, 20.0),
                    m.p(12.0, 3.5),
                ],
                stroke,
            );
            line(painter, &m, 12.0, 9.2, 12.0, 14.2, stroke);
            painter.circle_filled(m.p(12.0, 17.0), m.s(1.0), color);
        }
        Icon::External => {
            polyline(
                painter,
                vec![m.p(13.0, 4.0), m.p(20.0, 4.0), m.p(20.0, 11.0)],
                stroke,
            );
            line(painter, &m, 20.0, 4.0, 11.0, 13.0, stroke);
            polyline(
                painter,
                vec![
                    m.p(9.5, 5.5),
                    m.p(4.5, 5.5),
                    m.p(4.5, 19.5),
                    m.p(18.5, 19.5),
                    m.p(18.5, 14.5),
                ],
                stroke,
            );
        }
        Icon::Clock => {
            painter.circle_stroke(m.p(12.0, 12.0), m.s(8.6), stroke);
            polyline(
                painter,
                vec![m.p(12.0, 7.0), m.p(12.0, 12.2), m.p(15.8, 14.5)],
                stroke,
            );
        }
        Icon::Info => {
            painter.circle_stroke(m.p(12.0, 12.0), m.s(8.8), stroke);
            line(painter, &m, 12.0, 11.0, 12.0, 16.5, stroke);
            painter.circle_filled(m.p(12.0, 7.8), m.s(1.0), color);
        }
        Icon::Play => {
            polyline(
                painter,
                vec![
                    m.p(7.5, 4.5),
                    m.p(19.5, 12.0),
                    m.p(7.5, 19.5),
                    m.p(7.5, 4.5),
                ],
                stroke,
            );
        }
        Icon::Sliders => {
            line(painter, &m, 4.0, 7.0, 20.0, 7.0, stroke);
            line(painter, &m, 4.0, 12.0, 20.0, 12.0, stroke);
            line(painter, &m, 4.0, 17.0, 20.0, 17.0, stroke);
            painter.circle_filled(m.p(9.0, 7.0), m.s(2.1), color);
            painter.circle_filled(m.p(15.5, 12.0), m.s(2.1), color);
            painter.circle_filled(m.p(8.0, 17.0), m.s(2.1), color);
        }
    }
}

/// Marca do Cifra Viva: um disco-mostrador mostarda com barras de som em petróleo.
pub fn paint_logo(painter: &Painter, rect: Rect) {
    let center = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    painter.circle_filled(
        center + Vec2::new(0.0, 1.5),
        r,
        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 70),
    );
    painter.circle_filled(center, r, crate::theme::SUN);
    painter.circle_stroke(
        center,
        r - 2.0,
        Stroke::new(1.3, crate::theme::alpha(crate::theme::PETROL, 180)),
    );
    // Barras de onda sonora.
    let bar_heights = [0.42, 0.74, 1.0, 0.62, 0.36];
    let bar_w = r * 0.14;
    let gap = r * 0.085;
    let total = bar_heights.len() as f32 * bar_w + (bar_heights.len() - 1) as f32 * gap;
    let mut x = center.x - total * 0.5 + bar_w * 0.5;
    for h in bar_heights {
        let half = r * 0.60 * h * 0.5;
        let bar = Rect::from_min_max(
            Pos2::new(x - bar_w * 0.5, center.y - half),
            Pos2::new(x + bar_w * 0.5, center.y + half),
        );
        painter.rect_filled(bar, CornerRadius::same(2), crate::theme::PETROL);
        x += bar_w + gap;
    }
    // Ponto de "no ar".
    painter.circle_filled(
        center + Vec2::new(r * 0.62, -r * 0.62),
        r * 0.17,
        crate::theme::SIGNAL,
    );
    painter.circle_stroke(
        center + Vec2::new(r * 0.62, -r * 0.62),
        r * 0.17,
        Stroke::new(1.2, crate::theme::PETROL),
    );
}

/// Pequeno disco de vinil ilustrado para estados vazios.
pub fn paint_record(painter: &Painter, center: Pos2, radius: f32) {
    let ink = crate::theme::PETROL;
    painter.circle_filled(
        center + Vec2::new(0.0, radius * 0.06),
        radius,
        crate::theme::alpha(ink, 22),
    );
    painter.circle_filled(center, radius, ink);
    for i in 1..=4 {
        let rr = radius * (0.86 - i as f32 * 0.10);
        painter.circle_stroke(
            center,
            rr,
            Stroke::new(1.0, crate::theme::alpha(crate::theme::PAPER, 34)),
        );
    }
    painter.circle_filled(center, radius * 0.36, crate::theme::SIGNAL);
    painter.circle_stroke(center, radius * 0.36, Stroke::new(1.2, crate::theme::PAPER));
    painter.circle_filled(center, radius * 0.075, ink);
    // Brilho diagonal.
    painter.add(Shape::line(
        vec![
            center + Vec2::new(-radius * 0.72, -radius * 0.18),
            center + Vec2::new(-radius * 0.22, -radius * 0.70),
        ],
        Stroke::new(2.0, crate::theme::alpha(crate::theme::PAPER, 70)),
    ));
    painter.add(Shape::line(
        vec![
            center + Vec2::new(radius * 0.26, radius * 0.68),
            center + Vec2::new(radius * 0.72, radius * 0.22),
        ],
        Stroke::new(1.6, crate::theme::alpha(crate::theme::PAPER, 45)),
    ));
}
