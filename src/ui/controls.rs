//! Bottom bar: seek bar, transport buttons, volume and track menus.

use eframe::egui::{self, pos2, vec2, Align, Align2, FontId, Layout, Rect, Sense, Ui};

use super::icons::{self, Icon};
use super::{theme, UiState};
use crate::player::{Player, Repeat};

pub fn format_time(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

pub fn show(ui: &mut Ui, player: &mut Player, state: &mut UiState) {
    seek_bar(ui, player);
    ui.horizontal(|ui| {
        transport(ui, player);
        ui.add_space(8.0);
        let time_label = if state.show_remaining && player.status.duration > 0.0 {
            let remaining = (player.status.duration - player.status.time).max(0.0);
            format!("{}  /  -{}", format_time(player.status.time), format_time(remaining))
        } else {
            format!(
                "{}  /  {}",
                format_time(player.status.time),
                format_time(player.status.duration)
            )
        };
        if ui
            .add(egui::Label::new(time_label).sense(Sense::click()))
            .on_hover_text("Click to toggle remaining time")
            .clicked()
        {
            state.show_remaining = !state.show_remaining;
        }
        // The right-hand group is laid out from the edge inwards.
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icons::button(ui, Icon::Fullscreen, "Fullscreen (F)", false).clicked() {
                super::toggle_fullscreen(ui.ctx());
            }
            if icons::button(ui, Icon::Playlist, "Playlist (Ctrl+L)", false).clicked() {
                state.playlist_open = !state.playlist_open;
            }
            track_menus(ui, player);
            volume(ui, player);
        });
    });
}

/// Full-width timeline with chapter marks and a hover time.
fn seek_bar(ui: &mut Ui, player: &mut Player) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::click_and_drag());
    let duration = player.status.duration;
    let seekable = duration > 0.0 && !player.status.idle;
    let time_at = |x: f32| f64::from((x - rect.left()) / rect.width()).clamp(0.0, 1.0) * duration;
    let x_at = |t: f64| rect.left() + (t / duration.max(0.001)).clamp(0.0, 1.0) as f32 * rect.width();

    let active = seekable && (response.hovered() || response.dragged());
    let height = if active { 8.0 } else { 5.0 };
    let track = Rect::from_center_size(rect.center(), vec2(rect.width(), height));
    let painter = ui.painter();
    painter.rect_filled(track, height / 2.0, theme::RAISED);
    // While dragging, show the handle at the pointer immediately so scrubbing feels instant.
    let display_time = if seekable && response.dragged() {
        response.interact_pointer_pos().map_or(player.status.time, |p| time_at(p.x))
    } else {
        player.status.time
    };
    if seekable {
        let x = x_at(display_time);
        let played = Rect::from_min_max(track.min, pos2(x, track.max.y));
        painter.rect_filled(played, height / 2.0, theme::ACCENT);
        for &chapter in player.chapters.iter().filter(|c| **c > 0.0) {
            let cx = x_at(chapter);
            painter.vline(cx, track.y_range(), egui::Stroke::new(2.0, theme::SURFACE));
        }
        if active {
            painter.circle_filled(pos2(x, track.center().y), 7.0, theme::TEXT);
        }
    }
    if !seekable {
        return;
    }
    if let Some(pointer) = response.hover_pos() {
        let hx = pointer.x.clamp(rect.left(), rect.right());
        painter.vline(hx, track.y_range(), egui::Stroke::new(2.0, theme::TEXT.gamma_multiply(0.55)));
        // Drawn on the foreground layer so it is not clipped by the bar.
        let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("seek_time"));
        let top = ui.ctx().layer_painter(layer);
        let text = format_time(time_at(pointer.x));
        let at = pos2(pointer.x.clamp(rect.left() + 30.0, rect.right() - 30.0), rect.top() - 14.0);
        let galley = top.layout_no_wrap(text.clone(), FontId::proportional(14.0), theme::TEXT);
        top.rect_filled(
            Rect::from_center_size(at, galley.size() + vec2(14.0, 8.0)),
            6.0,
            theme::HOVER,
        );
        top.text(at, Align2::CENTER_CENTER, text, FontId::proportional(14.0), theme::TEXT);
    }
    if let Some(pointer) = response.interact_pointer_pos() {
        let target = time_at(pointer.x);
        if response.clicked() || response.drag_stopped() {
            player.seek_to(target, true);
        }
    }
}

fn transport(ui: &mut Ui, player: &mut Player) {
    let playing = !player.status.paused && !player.status.idle && !player.status.ended;
    let (icon, tip) =
        if playing { (Icon::Pause, "Pause (Space)") } else { (Icon::Play, "Play (Space)") };
    if icons::button(ui, Icon::Previous, "Previous (P)", false).clicked() {
        player.previous();
    }
    if icons::button(ui, icon, tip, true).clicked() {
        if player.status.idle {
            match player.playlist.is_empty() {
                true => player.open_files_dialog(false),
                false => player.play_index(0),
            }
        } else {
            player.toggle_pause();
        }
    }
    if icons::button(ui, Icon::Next, "Next (N)", false).clicked() {
        player.next();
    }
    if icons::button(ui, Icon::Stop, "Stop (S)", false).clicked() {
        player.stop();
    }
}

fn volume(ui: &mut Ui, player: &mut Player) {
    // Right-to-left layout: the slider is added first, then its button.
    let mut volume = player.status.volume;
    let response = ui.scope(|ui| {
        ui.spacing_mut().slider_width = 90.0;
        let v = &mut ui.style_mut().visuals;
        v.widgets.inactive.bg_fill = theme::TEXT;
        v.widgets.hovered.bg_fill = egui::Color32::WHITE;
        v.widgets.active.bg_fill = egui::Color32::WHITE;
        v.widgets.inactive.weak_bg_fill = theme::RAISED;
        let slider = egui::Slider::new(&mut volume, 0.0..=150.0).show_value(false).trailing_fill(true);
        ui.add(slider).on_hover_text(format!("Volume {volume:.0}%"))
    }).inner;
    if response.changed() {
        player.set_volume(volume);
    }
    let icon = if player.status.muted { Icon::Muted } else { Icon::Volume };
    if icons::button(ui, icon, "Mute (M)", false).clicked() {
        player.run(&["cycle", "mute"]);
    }
}

fn track_menus(ui: &mut Ui, player: &mut Player) {
    let repeat = match player.repeat {
        Repeat::Off => "Repeat: off",
        Repeat::All => "Repeat: all",
        Repeat::One => "Repeat: one",
    };
    if ui.button(repeat).on_hover_text("R").clicked() {
        player.cycle_repeat();
    }
    ui.menu_button(format!("{}x", player.status.speed), |ui| {
        for speed in [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0] {
            let current = (player.status.speed - speed).abs() < 0.001;
            if ui.selectable_label(current, format!("{speed}x")).clicked() {
                player.set_speed(speed);
                ui.close();
            }
        }
    });
    ui.menu_button("Subtitles", |ui| {
        track_list(ui, player, "sub", "sid");
        ui.separator();
        if ui.button("Load subtitle file...").clicked() {
            ui.close();
            player.load_subtitle_dialog();
        }
    });
    ui.menu_button("Audio", |ui| track_list(ui, player, "audio", "aid"));
}

/// Radio-style list of one kind of track, plus "Off".
fn track_list(ui: &mut Ui, player: &mut Player, kind: &str, property: &str) {
    ui.set_min_width(200.0);
    let tracks: Vec<_> = player
        .tracks
        .iter()
        .filter(|t| t.kind == kind)
        .map(|t| (t.id, t.label.clone(), t.selected))
        .collect();
    let none_selected = !tracks.iter().any(|t| t.2);
    if ui.radio(none_selected, "Off").clicked() {
        player.mpv.set(property, "no");
        ui.close();
    }
    for (id, label, selected) in tracks {
        if ui.radio(selected, label).clicked() {
            player.mpv.set(property, id);
            ui.close();
        }
    }
}
