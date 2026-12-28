//! Application shell: owns the player and runs one frame of the interface.

use eframe::{egui, glow};

use crate::player::Player;
use crate::{shortcuts, ui};

pub struct App {
    /// `Err` holds the startup problem (usually a missing libmpv).
    player: Result<Player, String>,
    ui: ui::UiState,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, initial: Vec<String>) -> Self {
        ui::theme::apply(&cc.egui_ctx);
        let player = Player::new(cc).map(|mut p| {
            p.open(&initial);
            p
        });
        Self { player, ui: ui::UiState::default() }
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let player = match &mut self.player {
            Ok(p) => p,
            Err(message) => return ui::startup_error(root, message),
        };
        player.update();
        shortcuts::handle(root.ctx(), player, &mut self.ui);
        ui::show(root, player, &mut self.ui);
    }

    /// Save state and free GPU resources while the GL context still exists.
    fn on_exit(&mut self, gl: Option<&glow::Context>) {
        if let Ok(player) = &mut self.player {
            player.shutdown(gl);
        }
    }
}
