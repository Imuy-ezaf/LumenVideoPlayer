//! Floating windows: open URL, shortcuts, media info and picture settings.

use eframe::egui::{self, Align2, Ui};

use super::{theme, UiState};
use crate::player::Player;
use crate::shortcuts::HELP;

fn window(title: &str) -> egui::Window<'_> {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .pivot(Align2::CENTER_CENTER)
}

pub fn show(ui: &mut Ui, player: &mut Player, state: &mut UiState) {
    let ctx = ui.ctx().clone();
    let center = ctx.content_rect().center();

    let mut open = state.url_open;
    window("Open URL or stream").open(&mut open).default_pos(center).show(&ctx, |ui| {
        let field = ui.add(
            egui::TextEdit::singleline(&mut state.url).hint_text("https://...").desired_width(420.0),
        );
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if (ui.button("Play").clicked() || enter) && !state.url.trim().is_empty() {
            player.open(&[state.url.trim().to_owned()]);
            state.url.clear();
            state.url_open = false;
        }
    });
    state.url_open &= open;

    window("Keyboard shortcuts").vscroll(true).max_height(ctx.content_rect().height() - 90.0).open(&mut state.help_open).default_pos(center).show(&ctx, |ui| {
        egui::Grid::new("help").striped(true).spacing([24.0, 4.0]).show(ui, |ui| {
            for (keys, action) in HELP {
                ui.label(egui::RichText::new(*keys).color(theme::ACCENT));
                ui.label(*action);
                ui.end_row();
            }
        });
    });

    window("Media information").open(&mut state.info_open).default_pos(center).show(&ctx, |ui| {
        egui::Grid::new("info").striped(true).spacing([24.0, 4.0]).show(ui, |ui| {
            for (label, property) in [
                ("Title", "media-title"),
                ("Path", "path"),
                ("Container", "file-format"),
                ("Video codec", "video-codec"),
                ("Audio codec", "audio-codec-name"),
                ("Audio channels", "audio-params/channel-count"),
                ("Sample rate (Hz)", "audio-params/samplerate"),
                ("Width", "width"),
                ("Height", "height"),
                ("Frame rate", "container-fps"),
                ("Bitrate (bps)", "video-bitrate"),
                ("Hardware decoding", "hwdec-current"),
                ("Dropped frames", "frame-drop-count"),
            ] {
                ui.label(egui::RichText::new(label).color(theme::MUTED));
                let value = player.mpv.get(property).unwrap_or_else(|| "-".into());
                ui.add(egui::Label::new(value).wrap());
                ui.end_row();
            }
        });
        if let Some(path) = player.mpv.get("path") {
            if !path.is_empty() {
                ui.add_space(6.0);
                if ui.button("Copy path").clicked() {
                    ui.ctx().copy_text(path);
                }
            }
        }
    });

    window("Picture and sync").open(&mut state.picture_open).default_pos(center).show(&ctx, |ui| {
        let sliders: [(&str, &str, f64, f64); 8] = [
            ("Brightness", "brightness", -100.0, 100.0),
            ("Contrast", "contrast", -100.0, 100.0),
            ("Saturation", "saturation", -100.0, 100.0),
            ("Gamma", "gamma", -100.0, 100.0),
            ("Hue", "hue", -100.0, 100.0),
            ("Video zoom", "video-zoom", -1.0, 2.0),
            ("Subtitle delay (s)", "sub-delay", -10.0, 10.0),
            ("Audio delay (s)", "audio-delay", -10.0, 10.0),
        ];
        for (label, property, min, max) in sliders {
            let mut value = player.mpv.number(property);
            if ui.add(egui::Slider::new(&mut value, min..=max).text(label)).changed() {
                player.mpv.set(property, value);
            }
        }
        ui.horizontal(|ui| {
            ui.label("Aspect ratio");
            for (label, value) in [
                ("Auto", "-1"),
                ("16:9", "16:9"),
                ("4:3", "4:3"),
                ("21:9", "21:9"),
                ("1:1", "1:1"),
            ] {
                if ui.button(label).clicked() {
                    player.mpv.set("video-aspect-override", value);
                }
            }
        });
        let mut high_quality = player.mpv.get("gpu-dumb-mode").as_deref() != Some("yes");
        if ui.checkbox(&mut high_quality, "High quality scaling (experimental)").changed() {
            player.mpv.set("gpu-dumb-mode", if high_quality { "auto" } else { "yes" });
        }
        if ui.button("Reset all").clicked() {
            for (_, property, ..) in sliders {
                player.mpv.set(property, 0);
            }
            player.mpv.set("video-aspect-override", "-1");
        }
    });
}
