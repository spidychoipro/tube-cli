# 📺 tube-cli

> Watch YouTube on your terminal

A lightweight TUI (Terminal User Interface) YouTube browser and player built with Rust. Search videos, browse results with keyboard navigation, and play them directly from your terminal using mpv.

![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-blue)

---

## ✨ Features

- 🔍 Search YouTube videos directly from your terminal
- 📋 Browse results in a clean, game-like list UI
- ▶️ Play videos instantly with mpv
- ⌨️ Fully keyboard-driven — no mouse needed
- 🚀 Fast and lightweight

---

## 📦 Dependencies

Make sure these are installed before running:

- [Rust](https://rustup.rs/) (for building)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) — fetches YouTube metadata
- [mpv](https://mpv.io/) — plays the video

Install on Arch/Fedora/Ubuntu:

```bash
# Arch
sudo pacman -S yt-dlp mpv

# Ubuntu / Debian
sudo apt install yt-dlp mpv

# Fedora
sudo dnf install yt-dlp mpv
```

---

## 🔧 Build & Run

```bash
git clone https://github.com/spidychoipro/tube-cli.git
cd tube-cli
cargo build --release
cargo run
```

---

## 🎮 Controls

| Key        | Action              |
|------------|---------------------|
| Type       | Enter search query  |
| `Enter`    | Search / Play video |
| `↑` / `↓` | Navigate results    |
| `r`        | Reset / New search  |
| `q` / `Esc`| Quit                |

---

## 🛠️ Built With

- [ratatui](https://github.com/ratatui-org/ratatui) — TUI framework
- [crossterm](https://github.com/crossterm-rs/crossterm) — terminal input/output
- [serde_json](https://github.com/serde-rs/json) — JSON parsing
- [anyhow](https://github.com/dtolnay/anyhow) — error handling

---

## 📄 License

MIT
