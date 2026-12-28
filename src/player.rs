//! Playback state and every action the interface can trigger.
//! mpv owns the playlist, so auto-advance, shuffle and repeat come from it.

use std::path::Path;
use std::time::Instant;

use eframe::{egui, glow};

use crate::mpv::{Event, Mpv};
use crate::settings::{config_dir, Settings};
use crate::video::Video;

// Ids for observed list properties.
const PLAYLIST: u64 = 1;
const TRACKS: u64 = 2;
const CHAPTERS: u64 = 3;

const MEDIA_EXTENSIONS: &[&str] = &[
    "3gp", "aac", "ac3", "avi", "flac", "flv", "m2ts", "m4a", "m4v", "mka", "mkv", "mov", "mp3",
    "mp4", "mpeg", "mpg", "mts", "ogg", "ogm", "ogv", "opus", "ts", "vob", "wav", "webm", "wma",
    "wmv",
];
const SUBTITLE_EXTENSIONS: &[&str] = &["ass", "srt", "ssa", "sub", "sup", "vtt"];

#[derive(Clone, Copy, PartialEq)]
pub enum Repeat {
    Off,
    All,
    One,
}

pub struct Track {
    pub id: i64,
    /// "video", "audio" or "sub".
    pub kind: String,
    pub label: String,
    pub selected: bool,
}

/// Values refreshed every frame.
#[derive(Default)]
pub struct Status {
    pub idle: bool,
    pub paused: bool,
    pub ended: bool,
    pub time: f64,
    pub duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub speed: f64,
    pub title: String,
    pub index: Option<usize>,
}

pub struct Player {
    pub mpv: Mpv,
    pub video: Video,
    pub settings: Settings,
    pub status: Status,
    pub playlist: Vec<String>,
    pub tracks: Vec<Track>,
    pub chapters: Vec<f64>,
    pub repeat: Repeat,
    /// Short on-screen message and when it appeared.
    pub toast: Option<(String, Instant)>,
    title_sent: String,
    ctx: egui::Context,
}

/// Last path component, used as a readable name.
pub fn display_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_owned())
}

fn has_extension(path: &str, list: &[&str]) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| list.contains(&e.to_ascii_lowercase().as_str()))
}

impl Player {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, String> {
        let settings = Settings::load();
        let resume_dir = config_dir().join("resume").to_string_lossy().into_owned();
        let volume = settings.volume.to_string();
        let mpv = Mpv::new(
            cc.egui_ctx.clone(),
            &[
                ("vo", "libmpv"),
                ("hwdec", "auto-copy-safe"),
                // mpv's simple renderer: reliable everywhere. The high quality
                // path can be switched on under Tools > Picture and sync.
                ("gpu-dumb-mode", "yes"),
                ("idle", "yes"),
                ("keep-open", "yes"),
                ("volume-max", "150"),
                ("volume", &volume),
                ("osd-level", "0"),
                ("sub-auto", "fuzzy"),
                ("audio-display", "embedded-first"),
                ("watch-later-dir", &resume_dir),
                ("resume-playback", "yes"),
            ],
        )?;
        let loader = cc.get_proc_address.clone().ok_or("OpenGL is not available")?;
        let video = Video::new(&mpv, loader, cc.egui_ctx.clone())?;
        mpv.observe(PLAYLIST, "playlist");
        mpv.observe(TRACKS, "track-list");
        mpv.observe(CHAPTERS, "chapter-list");
        Ok(Self {
            mpv,
            video,
            settings,
            status: Status::default(),
            playlist: Vec::new(),
            tracks: Vec::new(),
            chapters: Vec::new(),
            repeat: Repeat::Off,
            toast: None,
            title_sent: String::new(),
            ctx: cc.egui_ctx.clone(),
        })
    }

    /// Processes mpv events and refreshes the status snapshot.
    pub fn update(&mut self) {
        for event in self.mpv.events() {
            match event {
                Event::Changed(PLAYLIST) => self.read_playlist(),
                Event::Changed(TRACKS) => self.read_tracks(),
                Event::Changed(CHAPTERS) => self.read_chapters(),
                Event::Changed(_) => {}
                Event::FileLoaded => {
                    if let Some(path) = self.mpv.get("path") {
                        self.settings.remember(&path);
                    }
                }
                Event::Error(e) => self.notify(format!("Could not play that: {e}")),
            }
        }

        let m = &self.mpv;
        self.status = Status {
            idle: m.flag("idle-active"),
            paused: m.flag("pause"),
            ended: m.flag("eof-reached"),
            time: m.number("time-pos"),
            duration: m.number("duration"),
            volume: m.number("volume"),
            muted: m.flag("mute"),
            speed: m.number("speed"),
            title: m.get("media-title").unwrap_or_default(),
            index: m.get("playlist-pos").and_then(|v| v.parse().ok()),
        };

        let title = if self.status.title.is_empty() {
            "Lumen".to_owned()
        } else {
            format!("{} - Lumen", self.status.title)
        };
        if title != self.title_sent {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title_sent = title;
        }

        // Keep the clock and seek bar moving during playback.
        if !self.status.idle && !self.status.paused {
            self.ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    fn read_playlist(&mut self) {
        let count = self.mpv.number("playlist/count") as usize;
        self.playlist = (0..count)
            .map(|i| self.mpv.get(&format!("playlist/{i}/filename")).unwrap_or_default())
            .collect();
    }

    fn read_tracks(&mut self) {
        let count = self.mpv.number("track-list/count") as usize;
        self.tracks = (0..count)
            .map(|i| {
                let get = |key: &str| self.mpv.get(&format!("track-list/{i}/{key}"));
                let id = get("id").and_then(|v| v.parse().ok()).unwrap_or(0);
                let mut label = format!("Track {id}");
                for extra in [get("lang"), get("title")].into_iter().flatten() {
                    label.push_str(&format!("  ·  {extra}"));
                }
                Track {
                    id,
                    kind: get("type").unwrap_or_default(),
                    label,
                    selected: get("selected").as_deref() == Some("yes"),
                }
            })
            .collect();
    }

    fn read_chapters(&mut self) {
        let count = self.mpv.number("chapter-list/count") as usize;
        self.chapters = (0..count)
            .map(|i| self.mpv.number(&format!("chapter-list/{i}/time")))
            .collect();
    }

    pub fn notify(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), Instant::now()));
    }

    /// Runs a command and shows any failure to the user.
    pub fn run(&mut self, args: &[&str]) {
        if let Err(e) = self.mpv.command(args) {
            self.notify(format!("{}: {e}", args[0]));
        }
    }

    // ----- opening media -----

    /// Replaces the playlist with `items` (files, folders or URLs).
    pub fn open(&mut self, items: &[String]) {
        self.load(items, true);
    }

    fn load(&mut self, items: &[String], replace: bool) {
        if items.is_empty() {
            return;
        }
        // A lone subtitle file is attached to the current video instead.
        if items.len() == 1 && has_extension(&items[0], SUBTITLE_EXTENSIONS) && !self.status.idle {
            self.run(&["sub-add", &items[0]]);
            self.notify("Subtitles added");
            return;
        }
        let mut files = Vec::new();
        for item in items {
            if Path::new(item).is_dir() {
                collect_folder(Path::new(item), &mut files, 0);
            } else {
                files.push(item.clone());
            }
        }
        if files.is_empty() {
            return self.notify("No playable files there");
        }
        if replace {
            self.save_position();
            self.mpv.set("pause", "no");
        }
        for (i, file) in files.iter().enumerate() {
            let mode = if replace && i == 0 { "replace" } else { "append-play" };
            self.run(&["loadfile", file, mode]);
        }
    }

    // ----- transport -----

    pub fn toggle_pause(&mut self) {
        if self.status.ended {
            self.seek_to(0.0, true);
            self.mpv.set("pause", "no");
        } else {
            self.run(&["cycle", "pause"]);
        }
    }

    pub fn stop(&mut self) {
        self.save_position();
        self.run(&["stop"]);
    }

    pub fn next(&mut self) {
        self.step(1);
    }

    pub fn previous(&mut self) {
        self.step(-1);
    }

    fn step(&mut self, delta: isize) {
        let target = self.status.index.and_then(|i| i.checked_add_signed(delta));
        if let Some(i) = target.filter(|i| *i < self.playlist.len()) {
            self.play_index(i);
        }
    }

    pub fn play_index(&mut self, index: usize) {
        self.save_position();
        self.mpv.set("pause", "no");
        self.run(&["playlist-play-index", &index.to_string()]);
    }

    pub fn seek_by(&mut self, seconds: f64) {
        if !self.status.idle {
            self.run(&["seek", &seconds.to_string()]);
        }
    }

    /// `exact` is slower; keyframe seeking is used while dragging.
    pub fn seek_to(&mut self, seconds: f64, exact: bool) {
        let mode = if exact { "absolute+exact" } else { "absolute+keyframes" };
        self.run(&["seek", &seconds.to_string(), mode]);
    }

    pub fn set_volume(&mut self, volume: f64) {
        let volume = volume.clamp(0.0, 150.0).round();
        self.mpv.set("volume", volume);
        self.mpv.set("mute", "no");
        self.status.volume = volume;
        self.settings.volume = volume;
    }

    pub fn change_volume(&mut self, delta: f64) {
        self.set_volume(self.status.volume + delta);
        self.notify(format!("Volume {}%", self.status.volume));
    }

    pub fn set_speed(&mut self, speed: f64) {
        let speed = (speed.clamp(0.25, 4.0) * 100.0).round() / 100.0;
        self.mpv.set("speed", speed);
        self.status.speed = speed;
        self.notify(format!("Speed {speed}x"));
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat = match self.repeat {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        };
        self.mpv.set("loop-playlist", if self.repeat == Repeat::All { "inf" } else { "no" });
        self.mpv.set("loop-file", if self.repeat == Repeat::One { "inf" } else { "no" });
    }

    /// First press marks A, second marks B, third clears the loop.
    pub fn ab_loop(&mut self) {
        self.run(&["ab-loop"]);
        let a = self.mpv.get("ab-loop-a").filter(|v| v != "no");
        let b = self.mpv.get("ab-loop-b").filter(|v| v != "no");
        self.notify(match (a, b) {
            (Some(_), Some(_)) => "A-B loop on",
            (Some(_), None) => "Loop start (A) set",
            _ => "A-B loop off",
        });
    }

    pub fn screenshot(&mut self) {
        if !self.status.idle {
            self.run(&["screenshot"]);
            self.notify("Screenshot saved");
        }
    }

    pub fn save_position(&mut self) {
        // Finished files should start from the beginning next time.
        if !self.mpv.flag("idle-active") && !self.mpv.flag("eof-reached") {
            let _ = self.mpv.command(&["write-watch-later-config"]);
        }
    }

    pub fn shutdown(&mut self, gl: Option<&glow::Context>) {
        self.save_position();
        self.settings.save();
        self.video.destroy(gl);
    }

    // ----- dialogs -----

    pub fn open_files_dialog(&mut self, append: bool) {
        let picked = rfd::FileDialog::new()
            .add_filter("Media", MEDIA_EXTENSIONS)
            .add_filter("All files", &["*"])
            .pick_files();
        if let Some(paths) = picked {
            let items: Vec<String> =
                paths.iter().map(|p| p.to_string_lossy().into_owned()).collect();
            self.load(&items, !append);
        }
    }

    pub fn open_folder_dialog(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
            self.open(&[dir.to_string_lossy().into_owned()]);
        }
    }

    pub fn load_subtitle_dialog(&mut self) {
        let picked = rfd::FileDialog::new()
            .add_filter("Subtitles", SUBTITLE_EXTENSIONS)
            .pick_file();
        if let Some(path) = picked {
            self.run(&["sub-add", &path.to_string_lossy()]);
        }
    }
}

/// Recursively gathers media files in name order.
fn collect_folder(dir: &Path, out: &mut Vec<String>, depth: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort_by_key(|p| p.to_string_lossy().to_lowercase());
    for path in paths {
        let text = path.to_string_lossy().into_owned();
        if path.is_dir() && depth < 4 {
            collect_folder(&path, out, depth + 1);
        } else if has_extension(&text, MEDIA_EXTENSIONS) {
            out.push(text);
        }
    }
}
