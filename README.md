<img width="1182" height="752" alt="image" src="https://github.com/user-attachments/assets/84af8560-c0bd-40e2-981f-7a80f5e33024" />
# Lumen

A fast, lightweight desktop video player built with **Rust**, **libmpv**, and **egui** — featuring a frosted-glass dark UI, playlists, subtitles, and A-B looping.

> **Note:** This project was built with use of AI.

## Features

- **Frosted-glass dark UI** with dynamic window title and always-on-top mode (`T`)
- **Open anything**: files, folders, URLs/streams, and drag-and-drop
- **Playlist management**: search, shuffle, repeat, and reorder items (Move up / Move down)
- **Audio & subtitles**: track selection menus, external subtitles, and delay reset shortcuts (`Ctrl+G` / `Ctrl+H`)
- **Smooth scrubbing**: timeline with chapter marks, hover time preview, and click-to-toggle remaining time
- **Picture & sync controls**: brightness, contrast, saturation, gamma, hue, zoom, aspect ratio, and audio/subtitle delay
- **Right-click context menu**: Play/Pause, Fullscreen, Always on top, Picture & sync, Media info, Screenshot, A-B loop, and Open file
- **Media information**: codec, resolution, frame rate, audio channels, sample rate, bitrate, hardware decoding, dropped frames, and Copy path
- **Fullscreen** with auto-hiding controls
- **Extras**: speed control (`[` / `]`), frame stepping (`,` / `.`), A-B loop (`L`), and screenshots (`F12`)

Press `F1` inside Lumen to view all keyboard shortcuts.

## Install on Windows

1. Download **`LumenSetup.exe`** from the [Releases](https://github.com/imuy-ezaf/LumenVideoPlayer/releases) page.
2. Run `LumenSetup.exe` — it installs Lumen to `%LOCALAPPDATA%\Programs\Lumen`, creates Start Menu and Desktop shortcuts, and lets you launch Lumen right away.

## Build from Source (Windows)

1. Install Rust from https://rustup.rs (accept the Visual Studio C++ build tools if prompted).
2. Download `mpv-dev-x86_64-...7z` from [shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake/releases) and copy `libmpv-2.dll` into the project folder.
3. Double-click `build-windows.bat` (or run `cargo build --release`).
4. The built player ends up in `dist\lumen.exe`. Keep `libmpv-2.dll` next to `lumen.exe`.

## Project Layout

```text
src/
  mpv/           bindings and safe wrapper for libmpv
  video.rs       renders mpv video inside the egui window
  player.rs      playback state and actions
  ui/            controls, playlist, dialogs, theme, icons
  shortcuts.rs   keyboard shortcuts and F1 help table
  settings.rs    persisted volume and recent files
assets/          app icon (.png, .ico, embedded .rgba)
installer/       Windows setup scripts and single-file installer
```

## Not Included

Converting/transcoding, streaming to other devices, disc menus, equalizer, skins, and extensions.
