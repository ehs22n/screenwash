<div align="center">

# screenwash

**Turn any monitor into a fullscreen party light, ambient lamp, rainbow fade, or dead-pixel tester — straight from your terminal.**

<p>
  <a href="https://github.com/ehs22n/screenwash/actions/workflows/ci.yml"><img src="https://github.com/ehs22n/screenwash/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/ehs22n/screenwash/releases"><img src="https://img.shields.io/github/v/release/ehs22n/screenwash?style=flat-square&color=blue" alt="Release" /></a>
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue?style=flat-square" alt="Platforms" />
  <img src="https://img.shields.io/badge/rust-edition%202024-orange?style=flat-square" alt="Rust Edition 2024" />
  <img src="https://img.shields.io/badge/license-MIT-green?style=flat-square" alt="MIT License" />
</p>

<img src="docs/assets/hero.gif" alt="screenwash fullscreen party mode preview" width="760" />

</div>

---

## Why `screenwash`?

- **Single lightweight native binary** — built in Rust with `winit`, `softbuffer`, and `clap`.
- **Zero GPU driver headaches** — pure software framebuffer (`0x00RRGGBB` fill) that works smoothly on Windows, macOS, and Linux (X11 & Wayland).
- **12 built-in themes** — party, black & white, neon, fire, ocean, sunset, forest, pastel, police, cyberpunk, candle, and retro.
- **Human-friendly durations** — pass `300`, `250ms`, `1.5s`, or `1m` (with sensible defaults per mode and theme).
- **Live keyboard controls** — pause, switch modes/themes, adjust speed, tweak brightness, or toggle fullscreen without restarting.

---

## Installation

### macOS & Linux (`curl`)

```sh
curl -fsSL https://raw.githubusercontent.com/ehs22n/screenwash/main/install.sh | sh
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/ehs22n/screenwash/main/install.ps1 | iex
```

### Windows (WinGet — once published to `microsoft/winget-pkgs`)

```powershell
winget install ehs22n.screenwash
```

### From source (Cargo)

```sh
cargo install --path .
```

---

## Command Showcase

### Party Mode (default palette)

Cycles through 8 vibrant neon colors every `350ms`.

```sh
screenwash --party
```

![Party mode demo](docs/assets/party.gif)

---

### Rainbow Mode *(default when run with no flags)*

Smoothly sweeps through the full 360° HSV spectrum (`3.6s` per cycle by default).

```sh
screenwash --rainbow
```

![Rainbow mode demo](docs/assets/rainbow.gif)

---

### Black & White Mode

Alternates pure black and pure white — great for contrast tests, beat sync, or strobe flashes.

```sh
screenwash --black-white
# Aliases: --bw, --theme monochrome
# With custom speed: screenwash --black-white --interval 1.5s
# Even white/black flash: screenwash --black-white --strobe --interval 100ms
```

![Black and white mode demo](docs/assets/black-white.gif)

---

### Custom Palette & Smooth Blending

Pass any comma-separated mix of color names, `#hex`, or `r,g,b` values and add `--smooth` to blend between them.

```sh
screenwash --party --colors "red,cyan,#ff00aa" --smooth --interval 600ms
```

![Custom smooth palette demo](docs/assets/party-custom.gif)

---

### Strobe Mode

Rapidly flashes colors against black. *Preview below is slowed down for comfortable viewing.*

> **Photosensitivity warning:** `--strobe`, `--police`, and very low `--interval` values flash rapidly and may trigger discomfort or seizures in photosensitive individuals. Press `Esc` or `q` to quit immediately.

```sh
screenwash --strobe --colors "white,cyan" --interval 120ms
```

![Strobe mode demo](docs/assets/strobe.gif)

---

### Random Mode

Continuously jumps (or blends with `--smooth`) across high-saturation random colors.

```sh
screenwash --random
```

![Random mode demo](docs/assets/random.gif)

---

### Solid Color (dead-pixel testing & studio fill light)

Accepts 56 built-in names, `#rgb`, `#rrggbb`, bare 6-digit hex, or `r,g,b` triplets — with dimmer control via `-b` / `--brightness`.

```sh
screenwash red
screenwash "#ff0088" --brightness 0.7
screenwash "255,180,107"
```

![Solid color examples](docs/assets/solid.png)

---

## Built-in Themes

All 12 built-in themes run live from a single flag (or `--theme <NAME>`), each with its own default interval and transition style (`step` or `smooth`):

![All 12 built-in themes live grid](docs/assets/themes-grid.gif)

### Highlighted Theme Previews

```sh
screenwash --police --interval 180ms
```

![Police theme demo](docs/assets/police.gif)

```sh
screenwash --sunset --interval 1.2s
```

![Sunset theme demo](docs/assets/sunset.gif)

```sh
screenwash --ocean --interval 900ms
```

![Ocean theme demo](docs/assets/ocean.gif)

### Full Palette Overview

![Built-in theme palettes](docs/assets/themes-palettes.png)

For the full CLI reference (all flags, aliases, 56 named colors, and timing rules), see **[DOCS.md](DOCS.md)**.

---

## Keyboard & Mouse Controls

| Input | Action |
|---|---|
| `Esc` / `q` | Quit |
| `Space` | Pause / Resume |
| `F11` / `f` / Double-click | Toggle fullscreen / windowed |
| `s` | Toggle smooth color blending (`party` / `random`) |
| `t` | Cycle through all 12 built-in themes |
| `←` / `→` | Previous / Next color (or jump hue in `rainbow`) |
| `↑` / `↓` | Faster / Slower |
| `+` (or `=`) / `-` | Increase / Decrease brightness |
| `1` / `2` / `3` / `4` | Switch mode: `Party` / `Rainbow` / `Strobe` / `Random` |

---

## Project Layout

```text
.
├── src/
│   ├── lib.rs            # Library crate exports
│   ├── main.rs           # CLI parsing (clap) & config builder
│   ├── color.rs          # RGB/HSV math, parsers, named colors & themes
│   ├── app.rs            # Display-independent animation state machine
│   └── window.rs         # winit + softbuffer fullscreen renderer
├── tests/
│   ├── color_tests.rs    # Color, duration, and theme integration tests
│   └── app_tests.rs      # Animation state machine integration tests
├── docs/assets/          # Animated GIF & PNG command demos
├── packaging/winget/     # WinGet manifest templates (v1.6.0)
├── .github/workflows/    # Cross-platform CI & GitHub Release workflows
├── install.sh            # macOS/Linux curl installer
└── install.ps1           # Windows PowerShell installer
```

---

## Development & Releases

```sh
# Format, lint, and run tests
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo build --release
```

- **CI (`.github/workflows/ci.yml`)**: runs formatting, Clippy, tests, and release builds on Ubuntu, Windows, and macOS.
- **Release (`.github/workflows/release.yml`)**: pushing a tag (`v*`, e.g. `git tag v0.1.0 && git push origin v0.1.0`) builds archives for `windows-x64`, `windows-arm64`, `linux-x64`, `macos-x64`, and `macos-arm64`, publishes `checksums.txt`, and optionally opens a WinGet PR when `WINGET_PACKAGE_ID` and `WINGET_TOKEN` are configured. See [packaging/winget/README.md](packaging/winget/README.md).

---

## Photosensitivity Warning

Modes such as `--strobe`, `--police`, or very short `--interval` values flash rapidly and may trigger discomfort or seizures in photosensitive viewers. Press `Esc` or `q` at any time to exit.

## License

Licensed under the [MIT License](LICENSE).
