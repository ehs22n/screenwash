# Command-Line Reference

Complete reference for every mode, theme, option, color format, and interactive shortcut supported by `screenwash`.

> **Default behavior:** running `screenwash` with no flags starts fullscreen `--rainbow` mode at `300ms` (one full 360° hue cycle every `3.6s`), `100%` brightness, and `60 FPS`.

---

## 1. Playback Modes

| Command | Description | Default Interval |
|---|---|---|
| `screenwash` | Default mode (`--rainbow`) | `300ms` (`3.6s` full cycle) |
| `screenwash --party` | Cycles through the active palette | `350ms` (or theme default) |
| `screenwash --rainbow` *(alias: `--fade`)* | Smooth full HSV spectrum sweep | `300ms` (`3.6s` full cycle) |
| `screenwash --strobe` | Alternates palette colors with black ⚠️ | `120ms` |
| `screenwash --random` | Displays random vibrant colors | `450ms` |
| `screenwash <COLOR>` | Solid color (name, `#hex`, or `r,g,b`) | Static |

![Party mode demo](docs/assets/party.gif)

![Rainbow mode demo](docs/assets/rainbow.gif)

![Strobe mode demo](docs/assets/strobe.gif)

![Random mode demo](docs/assets/random.gif)

> **Tip:** `--strobe` can be combined with any theme or `--colors`. Pure black entries are automatically filtered out when `--strobe` is active (so `screenwash --black-white --strobe --interval 100ms` alternates crisp white and black frames evenly).

---

## 2. Built-in Themes

Every theme can be invoked via its direct flag or `--theme <NAME>`. Only one theme preset can be active per invocation.

![All 12 built-in themes live grid](docs/assets/themes-grid.gif)

![Built-in theme palettes](docs/assets/themes-palettes.png)

| Flag | `--theme` Name | Aliases | Default Interval | Transition | Description |
|---|---|---|---|---|---|
| `--party` | `party` | — | `350ms` | `step` | Vibrant neon party colors |
| `--black-white` | `black-white` | `--bw`, `b&w`, `mono`, `monochrome` | `400ms` | `step` | Pure black and white alternation |
| `--neon` | `neon` | — | `300ms` | `step` | Electric UV neon palette |
| `--fire` | `fire` | `--warm`, `flame`, `lava` | `500ms` | `smooth` | Flame red, orange, and amber glow |
| `--ocean` | `ocean` | `--cool`, `sea`, `water` | `900ms` | `smooth` | Deep sea blue to turquoise waves |
| `--sunset` | `sunset` | `dusk`, `sunrise` | `1200ms` | `smooth` | Warm coral, gold, and twilight violet |
| `--forest` | `forest` | `nature`, `green` | `1000ms` | `smooth` | Calm pine, moss, and sunlit green |
| `--pastel` | `pastel` | `soft` | `1000ms` | `smooth` | Soft pastel room light tones |
| `--police` | `police` | `siren`, `emergency` | `200ms` | `step` | Alternating red and blue flash ⚠️ |
| `--cyberpunk` | `cyberpunk` | `cyber` | `320ms` | `step` | High-contrast pink, cyan, yellow, indigo |
| `--candle` | `candle` | — | `650ms` | `smooth` | Warm ambient candle-like flicker |
| `--retro` | `retro` | `synth`, `synthwave` | `450ms` | `smooth` | 80s synthwave magenta, purple, and teal |

### Theme Command Examples

```sh
screenwash --black-white
```

![Black and white mode demo](docs/assets/black-white.gif)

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

---

## 3. Options & Flags

| Option | Short / Aliases | Accepted Values | Default | Description |
|---|---|---|---|---|
| `--interval <DURATION>` | `-i`, `--delay`, `--every`, `--time` | `300`, `250ms`, `1.5s`, `0.5s`, `1m` | Mode/theme default | Color change duration (clamped to `20ms`–`60s`) |
| `--colors <LIST>` | — | Comma-separated colors | Mode/theme palette | Custom palette (e.g. `"red,cyan,#ff00aa"`) |
| `--smooth` | — | Flag | Off (or theme default) | Smoothly blend between colors in `party` / `random` |
| `--brightness <LEVEL>` | `-b` | `0.05`–`1.0` | `1.0` | Output brightness multiplier |
| `--windowed` | `-w` | Flag | Off (fullscreen) | Start in a resizable desktop window |
| `--monitor <INDEX>` | `-m` | `0`-based integer | Primary monitor | Monitor index for fullscreen mode |
| `--fps <FPS>` | — | `1`–`240` | `60` | Maximum render frame rate |
| `--theme <NAME>` | — | Theme name or alias | — | Select a built-in theme by name |
| `--list-themes` | — | Flag | — | Print all built-in themes, intervals, and hex codes |
| `--list-colors` | — | Flag | — | Print all 56 built-in named colors |
| `--help` | `-h` | Flag | — | Print help summary |
| `--version` | `-V` | Flag | — | Print version |

```sh
screenwash --party --colors "red,cyan,#ff00aa" --smooth --interval 600ms
```

![Custom smooth palette demo](docs/assets/party-custom.gif)

---

## 4. Accepted Color Formats

Used by both positional `<COLOR>` and `--colors <LIST>`:

- **Named color** (case-insensitive): e.g. `red`, `cyan`, `hotpink`, `amber`, `emerald`, `ruby`, `sapphire`
- **Hex** (3 or 6 digits, with optional `#` for 6-digit): e.g. `#f0a`, `#ff0088`, `00ff88`
- **RGB triplet**: e.g. `"255,180,107"`

```sh
screenwash red
screenwash "#ff0088" --brightness 0.7
screenwash "255,180,107"
```

![Solid color examples](docs/assets/solid.png)

### Built-in Named Colors (56)

`red`, `green`, `blue`, `white`, `black`, `yellow`, `cyan`, `aqua`, `magenta`, `fuchsia`, `orange`, `pink`, `hotpink`, `purple`, `violet`, `indigo`, `lime`, `teal`, `turquoise`, `gold`, `coral`, `crimson`, `navy`, `sky`, `gray`, `grey`, `warm`, `cool`, `amber`, `emerald`, `mint`, `lavender`, `peach`, `rose`, `salmon`, `maroon`, `olive`, `silver`, `brown`, `chocolate`, `khaki`, `plum`, `orchid`, `chartreuse`, `beige`, `ivory`, `cream`, `slate`, `charcoal`, `bronze`, `copper`, `ice`, `cobalt`, `ruby`, `sapphire`, `scarlet`.

---

## 5. Interactive Controls

| Input | Action |
|---|---|
| `Esc` / `q` | Quit immediately |
| `Space` | Pause / Resume color cycling |
| `F11` / `f` / Double-click | Toggle fullscreen / windowed |
| `s` | Toggle smooth color blending (`party` / `random`) |
| `t` | Cycle through all 12 built-in themes |
| `←` / `→` | Previous / Next color (or jump hue ±30° in `rainbow`) |
| `↑` / `↓` | Speed up (×0.75 interval) / Slow down (×1.33 interval) |
| `+` (or `=`) / `-` | Increase / Decrease brightness by `10%` |
| `1` / `2` / `3` / `4` | Switch mode live: `Party` / `Rainbow` / `Strobe` / `Random` |

---

## 6. More Practical Recipes

```sh
# Slow ambient room lighting at 50% brightness
screenwash --sunset --interval 2s --brightness 0.5

# Cozy warm candle flicker in a window
screenwash --candle --windowed

# Dead-pixel inspection sequence
screenwash red
screenwash green
screenwash blue
screenwash white
screenwash black

# Display on a secondary monitor
screenwash --party --monitor 1

# Print all themes or colors
screenwash --list-themes
screenwash --list-colors
```

---

## Photosensitivity Warning

Using `--strobe`, `--police`, or very small `--interval` values produces rapidly flashing colors that may trigger discomfort or seizures in photosensitive individuals. Press `Esc` or `q` to exit immediately.
