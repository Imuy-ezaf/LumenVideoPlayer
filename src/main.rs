//! Lumen: a clean video player built on libmpv (engine) and egui (interface).
//!
//! Module map:
//!   mpv/       raw bindings and a safe wrapper around libmpv
//!   video.rs   draws mpv's video output inside the egui window
//!   player.rs  playback state and user actions
//!   settings.rs  persisted volume and recent files
//!   shortcuts.rs keyboard controls
//!   ui/        everything visible
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod mpv;
mod player;
mod settings;
mod shortcuts;
mod ui;
mod video;

use eframe::egui;

fn main() -> eframe::Result {
    // Files, folders or URLs passed on the command line ("Open with...").
    let initial: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();

    let icon = std::sync::Arc::new(egui::IconData {
        rgba: include_bytes!("../assets/icon_64.rgba").to_vec(),
        width: 64,
        height: 64,
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Lumen")
            .with_icon(icon)
            .with_inner_size([1180.0, 720.0])
            .with_min_inner_size([720.0, 420.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "Lumen",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, initial)))),
    )
}
