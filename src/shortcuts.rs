//! Keyboard controls. The table in `HELP` is what the in-app help shows.

use eframe::egui::{self, Key, Modifiers};

use crate::player::Player;
use crate::ui::UiState;

pub const HELP: &[(&str, &str)] = &[
    ("Space", "Play / pause"),
    ("Left / Right", "Seek 5 seconds"),
    ("Shift + Left / Right", "Seek 60 seconds"),
    ("Up / Down", "Volume"),
    ("M", "Mute"),
    ("F or F11", "Fullscreen"),
    ("Esc", "Leave fullscreen"),
    ("N / P", "Next / previous"),
    ("S", "Stop"),
    ("[ / ]", "Slower / faster"),
    ("Backspace", "Normal speed"),
    (", / .", "Previous / next frame"),
    ("V", "Cycle subtitles"),
    ("B", "Cycle audio track"),
    ("G / H", "Subtitle delay -/+"),
    ("Ctrl + G / H", "Reset sub / audio delay"),
    ("T", "Always on top"),
    ("L", "A-B loop"),
    ("R", "Repeat mode"),
    ("F12", "Screenshot"),
    ("Ctrl + O", "Open files"),
    ("Ctrl + L", "Toggle playlist"),
    ("Ctrl + U", "Open URL"),
    ("I", "Media information"),
    ("F1", "This help"),
];

pub fn handle(ctx: &egui::Context, player: &mut Player, ui: &mut UiState) {
    // Don't steal keys while the user is typing in a text box.
    if ctx.egui_wants_keyboard_input() {
        return;
    }
    let pressed = |mods: Modifiers, key: Key| ctx.input_mut(|i| i.consume_key(mods, key));
    let none = Modifiers::NONE;

    // Modified combinations are checked before plain keys.
    if pressed(Modifiers::COMMAND, Key::O) {
        player.open_files_dialog(false);
    }
    if pressed(Modifiers::COMMAND, Key::L) {
        ui.playlist_open = !ui.playlist_open;
    }
    if pressed(Modifiers::COMMAND, Key::U) {
        ui.url_open = true;
    }
    if pressed(Modifiers::COMMAND, Key::G) {
        player.mpv.set("sub-delay", 0);
    }
    if pressed(Modifiers::COMMAND, Key::H) {
        player.mpv.set("audio-delay", 0);
    }
    if pressed(Modifiers::SHIFT, Key::ArrowLeft) {
        player.seek_by(-60.0);
    }
    if pressed(Modifiers::SHIFT, Key::ArrowRight) {
        player.seek_by(60.0);
    }

    if pressed(none, Key::Space) {
        player.toggle_pause();
    }
    if pressed(none, Key::ArrowLeft) {
        player.seek_by(-5.0);
    }
    if pressed(none, Key::ArrowRight) {
        player.seek_by(5.0);
    }
    if pressed(none, Key::ArrowUp) {
        player.change_volume(5.0);
    }
    if pressed(none, Key::ArrowDown) {
        player.change_volume(-5.0);
    }
    if pressed(none, Key::M) {
        player.run(&["cycle", "mute"]);
    }
    if pressed(none, Key::F) || pressed(none, Key::F11) {
        crate::ui::toggle_fullscreen(ctx);
    }
    if pressed(none, Key::T) {
        crate::ui::toggle_always_on_top(ctx, ui);
    }
    if pressed(none, Key::Escape) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
    }
    if pressed(none, Key::N) {
        player.next();
    }
    if pressed(none, Key::P) {
        player.previous();
    }
    if pressed(none, Key::S) {
        player.stop();
    }
    if pressed(none, Key::OpenBracket) {
        player.set_speed(player.status.speed - 0.25);
    }
    if pressed(none, Key::CloseBracket) {
        player.set_speed(player.status.speed + 0.25);
    }
    if pressed(none, Key::Backspace) {
        player.set_speed(1.0);
    }
    if pressed(none, Key::Comma) {
        player.run(&["frame-back-step"]);
    }
    if pressed(none, Key::Period) {
        player.run(&["frame-step"]);
    }
    if pressed(none, Key::V) {
        player.run(&["cycle", "sid"]);
    }
    if pressed(none, Key::B) {
        player.run(&["cycle", "aid"]);
    }
    if pressed(none, Key::G) {
        player.run(&["add", "sub-delay", "-0.1"]);
    }
    if pressed(none, Key::H) {
        player.run(&["add", "sub-delay", "0.1"]);
    }
    if pressed(none, Key::L) {
        player.ab_loop();
    }
    if pressed(none, Key::R) {
        player.cycle_repeat();
    }
    if pressed(none, Key::F12) {
        player.screenshot();
    }
    if pressed(none, Key::I) {
        ui.info_open = !ui.info_open;
    }
    if pressed(none, Key::F1) {
        ui.help_open = !ui.help_open;
    }
}
