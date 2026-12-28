//! Playlist panel.

use eframe::egui::{self, Ui};

use super::theme;
use crate::player::{display_name, Player};

pub fn show(ui: &mut Ui, player: &mut Player, filter: &mut String) {
    ui.horizontal(|ui| {
        ui.heading("Playlist");
        ui.label(egui::RichText::new(player.playlist.len().to_string()).color(theme::MUTED));
    });
    ui.horizontal(|ui| {
        if ui.button("Add").clicked() {
            player.open_files_dialog(true);
        }
        if ui.button("Shuffle").clicked() {
            player.run(&["playlist-shuffle"]);
        }
        if ui.button("Clear").clicked() {
            // Keeps the file that is playing.
            player.run(&["playlist-clear"]);
        }
    });
    ui.add(egui::TextEdit::singleline(filter).hint_text("Search").desired_width(f32::INFINITY));
    ui.separator();

    let needle = filter.to_lowercase();
    let rows: Vec<(usize, String)> = player
        .playlist
        .iter()
        .enumerate()
        .map(|(i, path)| (i, display_name(path)))
        .filter(|(_, name)| name.to_lowercase().contains(&needle))
        .collect();

    let row_height = ui.spacing().interact_size.y;
    egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, row_height, rows.len(), |ui, range| {
        for (index, name) in &rows[range] {
            let current = player.status.index == Some(*index);
            let button = egui::Button::selectable(current, format!("{}.  {name}", index + 1))
                .truncate()
                .min_size(egui::vec2(ui.available_width(), row_height));
            let response = ui.add(button);
            if response.clicked() {
                player.play_index(*index);
            }
            response.context_menu(|ui| {
                let len = player.playlist.len();
                if *index > 0 && ui.button("Move up").clicked() {
                    let from = index.to_string();
                    let to = (index - 1).to_string();
                    player.run(&["playlist-move", &from, &to]);
                    ui.close();
                }
                if *index + 1 < len && ui.button("Move down").clicked() {
                    let from = index.to_string();
                    let to = (index + 2).to_string();
                    player.run(&["playlist-move", &from, &to]);
                    ui.close();
                }
                if ui.button("Remove from playlist").clicked() {
                    player.run(&["playlist-remove", &index.to_string()]);
                    ui.close();
                }
            });
        }
    });
}
