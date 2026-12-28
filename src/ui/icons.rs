//! Icon buttons drawn with shapes, so they stay sharp at any scale and do not
//! depend on which symbols a font happens to contain.

use eframe::egui::{
    self, pos2, vec2, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
};

use super::theme;

#[derive(Clone, Copy)]
pub enum Icon {
    Play,
    Pause,
    Stop,
    Previous,
    Next,
    Volume,
    Muted,
    Fullscreen,
    Playlist,
}

/// A square button with a tooltip. `primary` draws a filled accent circle.
pub fn button(ui: &mut Ui, icon: Icon, tooltip: &str, primary: bool) -> Response {
    let side = if primary { 44.0 } else { 34.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::click());
    let painter = ui.painter();
    if primary {
        let fill = if response.hovered() {
            theme::ACCENT.gamma_multiply(0.85)
        } else {
            theme::ACCENT
        };
        painter.circle_filled(rect.center(), side / 2.0, fill);
    } else if response.hovered() {
        painter.rect_filled(rect, 8.0, theme::HOVER);
    }
    let color = if primary { Color32::WHITE } else { theme::TEXT };
    draw(painter, icon, Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), color);
    response.on_hover_text(tooltip)
}

fn draw(p: &egui::Painter, icon: Icon, r: Rect, color: Color32) {
    let at = |x: f32, y: f32| -> Pos2 { pos2(r.left() + x * r.width(), r.top() + y * r.height()) };
    let fill = |points: Vec<Pos2>| {
        p.add(Shape::convex_polygon(points, color, Stroke::NONE));
    };
    let block = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_filled(Rect::from_min_max(at(x0, y0), at(x1, y1)), 1.0, color);
    };
    let stroke = Stroke::new(1.8, color);
    let line = |points: Vec<Pos2>| {
        p.add(Shape::line(points, stroke));
    };

    match icon {
        Icon::Play => fill(vec![at(0.2, 0.05), at(0.95, 0.5), at(0.2, 0.95)]),
        Icon::Pause => {
            block(0.17, 0.08, 0.40, 0.92);
            block(0.60, 0.08, 0.83, 0.92);
        }
        Icon::Stop => block(0.14, 0.14, 0.86, 0.86),
        Icon::Previous => {
            block(0.08, 0.12, 0.24, 0.88);
            fill(vec![at(0.92, 0.12), at(0.92, 0.88), at(0.28, 0.5)]);
        }
        Icon::Next => {
            fill(vec![at(0.08, 0.12), at(0.72, 0.5), at(0.08, 0.88)]);
            block(0.76, 0.12, 0.92, 0.88);
        }
        Icon::Volume | Icon::Muted => {
            block(0.0, 0.33, 0.24, 0.67);
            fill(vec![at(0.18, 0.33), at(0.52, 0.05), at(0.52, 0.95), at(0.18, 0.67)]);
            if matches!(icon, Icon::Muted) {
                line(vec![at(0.66, 0.32), at(1.0, 0.68)]);
                line(vec![at(1.0, 0.32), at(0.66, 0.68)]);
            } else {
                line(vec![at(0.68, 0.32), at(0.78, 0.5), at(0.68, 0.68)]);
                line(vec![at(0.82, 0.15), at(1.0, 0.5), at(0.82, 0.85)]);
            }
        }
        Icon::Fullscreen => {
            for (x, y, dx, dy) in
                [(0.0, 0.0, 1.0, 1.0), (1.0, 0.0, -1.0, 1.0), (0.0, 1.0, 1.0, -1.0), (1.0, 1.0, -1.0, -1.0)]
            {
                line(vec![at(x, y + 0.35 * dy), at(x, y), at(x + 0.35 * dx, y)]);
            }
        }
        Icon::Playlist => {
            p.rect_stroke(r, 2.0, stroke, StrokeKind::Inside);
            line(vec![at(0.62, 0.0), at(0.62, 1.0)]);
        }
    }
}
