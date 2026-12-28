//! Colours and spacing. Clean frosted-glass dark theme.

use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke, TextStyle};

pub const BACKGROUND: Color32 = Color32::from_rgb(8, 9, 13);
pub const SURFACE: Color32 = Color32::from_rgba_premultiplied(24, 28, 38, 185);
pub const GLASS_BORDER: Color32 = Color32::from_rgba_premultiplied(36, 38, 44, 38);
pub const RAISED: Color32 = Color32::from_rgba_premultiplied(22, 24, 28, 22);
pub const HOVER: Color32 = Color32::from_rgba_premultiplied(38, 42, 48, 38);
pub const ACCENT: Color32 = Color32::from_rgb(112, 168, 255);
pub const TEXT: Color32 = Color32::from_rgb(245, 247, 252);
pub const MUTED: Color32 = Color32::from_rgb(168, 176, 196);

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        let v = &mut style.visuals;
        v.panel_fill = SURFACE;
        v.window_fill = Color32::from_rgba_unmultiplied(20, 22, 31, 238);
        v.window_stroke = Stroke::new(1.0, GLASS_BORDER);
        v.extreme_bg_color = BACKGROUND;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = ACCENT.gamma_multiply(0.42);
        v.selection.stroke = Stroke::new(1.0, ACCENT);
        v.window_corner_radius = CornerRadius::same(14);
        v.menu_corner_radius = CornerRadius::same(12);
        for (widget, fill, border) in [
            (&mut v.widgets.inactive, RAISED, GLASS_BORDER),
            (&mut v.widgets.hovered, HOVER, Color32::from_rgba_unmultiplied(255, 255, 255, 42)),
            (&mut v.widgets.active, ACCENT, ACCENT),
            (&mut v.widgets.open, HOVER, Color32::from_rgba_unmultiplied(255, 255, 255, 42)),
        ] {
            widget.weak_bg_fill = fill;
            widget.bg_fill = fill;
            widget.bg_stroke = Stroke::new(1.0, border);
            widget.corner_radius = CornerRadius::same(9);
        }
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 30.0;
        style.text_styles.insert(TextStyle::Body, FontId::proportional(14.5));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        style.text_styles.insert(TextStyle::Heading, FontId::proportional(21.0));
    });
}
