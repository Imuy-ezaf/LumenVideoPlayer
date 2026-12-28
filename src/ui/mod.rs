//! Window layout. Docked bars when windowed; auto-hiding overlays in fullscreen.

pub mod controls;
mod dialogs;
mod icons;
mod sidebar;
pub mod theme;

use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Rect, Sense, Ui};

use crate::player::{display_name, Player};

/// How long fullscreen controls stay after the mouse stops.
const HIDE_AFTER: Duration = Duration::from_millis(2500);

pub struct UiState {
    pub playlist_open: bool,
    pub help_open: bool,
    pub info_open: bool,
    pub picture_open: bool,
    pub url_open: bool,
    pub show_remaining: bool,
    pub always_on_top: bool,
    url: String,
    filter: String,
    last_activity: Instant,
    last_window_title: String,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            playlist_open: false,
            help_open: false,
            info_open: false,
            picture_open: false,
            url_open: false,
            show_remaining: false,
            always_on_top: false,
            url: String::new(),
            filter: String::new(),
            last_activity: Instant::now(),
            last_window_title: String::from("Lumen"),
        }
    }
}

pub fn toggle_fullscreen(ctx: &egui::Context) {
    let on = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!on));
}

pub fn toggle_always_on_top(ctx: &egui::Context, state: &mut UiState) {
    state.always_on_top = !state.always_on_top;
    let level = if state.always_on_top {
        egui::WindowLevel::AlwaysOnTop
    } else {
        egui::WindowLevel::Normal
    };
    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
}

pub fn startup_error(ui: &mut Ui, message: &str) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.3);
            ui.heading("Lumen could not start the video engine");
            ui.label(message);
            ui.add_space(12.0);
            ui.label(if cfg!(windows) {
                "Put libmpv-2.dll in the same folder as lumen.exe, then start Lumen again."
            } else {
                "Install libmpv (for example the libmpv2 package), then start Lumen again."
            });
            ui.hyperlink_to("Where to get mpv", "https://mpv.io/installation/");
        });
    });
}

pub fn show(root: &mut Ui, player: &mut Player, state: &mut UiState) {
    handle_drops(root.ctx(), player);
    let desired_title = if player.status.idle || player.status.title.is_empty() {
        String::from("Lumen")
    } else {
        format!("{} — Lumen", player.status.title)
    };
    if desired_title != state.last_window_title {
        root.ctx().send_viewport_cmd(egui::ViewportCommand::Title(desired_title.clone()));
        state.last_window_title = desired_title;
    }
    let fullscreen = root.input(|i| i.viewport().fullscreen.unwrap_or(false));

    if !fullscreen {
        let frame = egui::Frame::new()
            .fill(theme::SURFACE)
            .stroke(egui::Stroke::new(1.0, theme::GLASS_BORDER))
            .inner_margin(egui::Margin::symmetric(14, 8));
        egui::Panel::top("top").frame(frame).show_separator_line(false).show(root, |ui| {
            top_bar(ui, player, state)
        });
        egui::Panel::bottom("controls").frame(frame).show_separator_line(false).show(root, |ui| {
            controls::show(ui, player, state)
        });
        if state.playlist_open {
            egui::Panel::right("playlist")
                .frame(frame)
                .default_size(300.0)
                .min_size(220.0)
                .show(root, |ui| sidebar::show(ui, player, &mut state.filter));
        }
    }

    egui::CentralPanel::no_frame().show(root, |ui| stage(ui, player, state));

    if fullscreen {
        overlay(root.ctx(), player, state);
    }
    dialogs::show(root, player, state);
    toast(root.ctx(), player);
}

fn top_bar(ui: &mut Ui, player: &mut Player, state: &mut UiState) {
    ui.horizontal(|ui| {
        ui.menu_button("Open", |ui| {
            ui.set_min_width(180.0);
            if ui.button("Files...   Ctrl+O").clicked() {
                ui.close();
                player.open_files_dialog(false);
            }
            if ui.button("Folder...").clicked() {
                ui.close();
                player.open_folder_dialog();
            }
            if ui.button("URL or stream...   Ctrl+U").clicked() {
                ui.close();
                state.url_open = true;
            }
            if !player.settings.recent.is_empty() {
                ui.separator();
                ui.label(egui::RichText::new("Recent").color(theme::MUTED));
                for path in player.settings.recent.clone() {
                    if ui.button(display_name(&path)).on_hover_text(&path).clicked() {
                        ui.close();
                        player.open(&[path]);
                    }
                }
                ui.separator();
                if ui.button("Clear recent").clicked() {
                    player.settings.recent.clear();
                    player.settings.save();
                    ui.close();
                }
            }
        });
        ui.menu_button("Tools", |ui| {
            ui.set_min_width(200.0);
            let items: [(&str, &mut bool); 3] = [
                ("Picture and sync", &mut state.picture_open),
                ("Media information", &mut state.info_open),
                ("Keyboard shortcuts", &mut state.help_open),
            ];
            for (label, flag) in items {
                if ui.button(label).clicked() {
                    *flag = true;
                    ui.close();
                }
            }
            ui.separator();
            if ui.button("Screenshot   F12").clicked() {
                player.screenshot();
                ui.close();
            }
            if ui.button("A-B loop   L").clicked() {
                player.ab_loop();
                ui.close();
            }
            if ui.checkbox(&mut state.always_on_top, "Always on top   T").changed() {
                let level = if state.always_on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                };
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                ui.close();
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(8.0);
                let title = egui::RichText::new(&player.status.title).color(theme::MUTED);
                ui.add(egui::Label::new(title).truncate());
            });
        });
    });
}

/// The video area, or a welcome screen when nothing is loaded.
fn stage(ui: &mut Ui, player: &mut Player, state: &mut UiState) {
    let rect = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(rect, Sense::click());
    ui.painter().rect_filled(rect, 0.0, theme::BACKGROUND);

    if player.status.idle {
        welcome(ui, player, rect);
        return;
    }
    player.video.paint(ui.painter(), rect);
    if response.double_clicked() {
        // The first click of the pair toggled pause; undo it.
        player.toggle_pause();
        toggle_fullscreen(ui.ctx());
    } else if response.clicked() {
        player.toggle_pause();
    }
    response.context_menu(|ui| {
        let play_label = if player.status.paused { "Play" } else { "Pause" };
        if ui.button(format!("{play_label}   Space")).clicked() {
            player.toggle_pause();
            ui.close();
        }
        if ui.button("Fullscreen   F").clicked() {
            toggle_fullscreen(ui.ctx());
            ui.close();
        }
        if ui.button("Always on top   T").clicked() {
            toggle_always_on_top(ui.ctx(), state);
            ui.close();
        }
        ui.separator();
        if ui.button("Picture and sync").clicked() {
            state.picture_open = true;
            ui.close();
        }
        if ui.button("Media information   I").clicked() {
            state.info_open = true;
            ui.close();
        }
        if ui.button("Screenshot   F12").clicked() {
            player.screenshot();
            ui.close();
        }
        if ui.button("A-B loop   L").clicked() {
            player.ab_loop();
            ui.close();
        }
        ui.separator();
        if ui.button("Open file...   Ctrl+O").clicked() {
            player.open_files_dialog(false);
            ui.close();
        }
    });
    let scroll = ui.input(|i| i.smooth_scroll_delta().y);
    if response.hovered() && scroll != 0.0 {
        player.change_volume(f64::from(scroll.signum() * 2.0));
    }
}

fn welcome(ui: &mut Ui, player: &mut Player, rect: Rect) {
    let c = rect.center();
    let painter = ui.painter();
    painter.text(c - egui::vec2(0.0, 56.0), Align2::CENTER_CENTER, "Drop a video here",
        FontId::proportional(30.0), theme::TEXT);
    painter.text(c - egui::vec2(0.0, 20.0), Align2::CENTER_CENTER,
        "Files, folders and subtitle files all work  ·  F1 shows shortcuts",
        FontId::proportional(15.0), theme::MUTED);
    let button = Rect::from_center_size(c + egui::vec2(0.0, 36.0), egui::vec2(160.0, 40.0));
    let open = egui::Button::new(egui::RichText::new("Open file").color(Color32::WHITE))
        .fill(theme::ACCENT);
    if ui.put(button, open).clicked() {
        player.open_files_dialog(false);
    }
}

/// Fullscreen controls that appear when the mouse moves.
fn overlay(ctx: &egui::Context, player: &mut Player, state: &mut UiState) {
    let screen = ctx.content_rect();
    let moved = ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_down());
    if moved {
        state.last_activity = Instant::now();
    }
    let over_bar = ctx.pointer_hover_pos().is_some_and(|p| p.y > screen.bottom() - 120.0);
    let menu_open = egui::Popup::is_any_open(ctx);
    let idle = state.last_activity.elapsed();
    if idle > HIDE_AFTER && !over_bar && !menu_open && !player.status.paused {
        ctx.set_cursor_icon(egui::CursorIcon::None);
        return;
    }
    ctx.request_repaint_after(HIDE_AFTER.saturating_sub(idle) + Duration::from_millis(50));

    let fill = theme::SURFACE;
    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, theme::GLASS_BORDER))
        .corner_radius(16)
        .inner_margin(14);
    let width = (screen.width() - 80.0).min(1100.0);
    egui::Area::new(egui::Id::unique("overlay"))
        .anchor(Align2::CENTER_BOTTOM, [0.0, -24.0])
        .show(ctx, |ui| {
            frame.show(ui, |ui| {
                ui.set_width(width);
                controls::show(ui, player, state);
            });
        });
    if state.playlist_open {
        egui::Area::new(egui::Id::unique("overlay_playlist"))
            .anchor(Align2::RIGHT_TOP, [-24.0, 24.0])
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.set_height(screen.height() - 220.0);
                    sidebar::show(ui, player, &mut state.filter);
                });
            });
    }
}

fn handle_drops(ctx: &egui::Context, player: &mut Player) {
    let dropped: Vec<String> = ctx.input(|i| {
        i.raw
            .dropped_files
            .iter()
            .map(|f| f.path())
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    });
    player.open(&dropped);
}

/// Brief message in the top-left of the video.
fn toast(ctx: &egui::Context, player: &mut Player) {
    let Some((text, since)) = &player.toast else { return };
    let age = since.elapsed();
    if age > Duration::from_millis(1800) {
        player.toast = None;
        return;
    }
    egui::Area::new(egui::Id::unique("toast"))
        .anchor(Align2::LEFT_TOP, [20.0, 64.0])
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new().fill(theme::RAISED).corner_radius(8).inner_margin(10).show(ui, |ui| {
                ui.add(egui::Label::new(text).extend());
            });
        });
    ctx.request_repaint_after(Duration::from_millis(1800).saturating_sub(age));
}
