//! Tiny persisted settings: volume and recently opened media.

use std::path::PathBuf;

const MAX_RECENT: usize = 12;

pub struct Settings {
    pub volume: f64,
    pub recent: Vec<String>,
}

/// Per-user folder for settings and resume positions.
pub fn config_dir() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("lumen")
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Self { volume: 100.0, recent: Vec::new() };
        let text = std::fs::read_to_string(config_dir().join("settings.txt")).unwrap_or_default();
        for line in text.lines() {
            match line.split_once('=') {
                Some(("volume", v)) => s.volume = v.parse().unwrap_or(100.0),
                Some(("recent", v)) => s.recent.push(v.to_owned()),
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let mut text = format!("volume={}\n", self.volume);
        for item in &self.recent {
            text.push_str(&format!("recent={item}\n"));
        }
        let dir = config_dir();
        // Losing settings is harmless, so write errors are ignored.
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("settings.txt"), text);
    }

    pub fn remember(&mut self, path: &str) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_owned());
        self.recent.truncate(MAX_RECENT);
    }
}
