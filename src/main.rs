use clap::Parser;

use screenwash::app::{AppConfig, Mode};
use screenwash::color::{
    DEFAULT_PARTY_PALETTE, NAMED_COLORS, Rgb, THEMES, find_theme, parse_color, parse_duration_ms,
    parse_palette,
};
use screenwash::window;

#[derive(Debug, Parser)]
#[command(
    name = "screenwash",
    version,
    about = "Cross-platform fullscreen color & party-light CLI",
    after_help = "\
CONTROLS (inside the window):
  Esc / q       Quit
  Space         Pause / Resume
  F11 / f       Toggle fullscreen (or double-click)
  s             Toggle smooth transition (party / random)
  t             Cycle built-in color themes
  Left / Right  Previous / Next color
  Up / Down     Faster / Slower
  + / -         Brighter / Dimmer
  1 / 2 / 3 / 4 Switch mode: Party / Rainbow / Strobe / Random

EXAMPLES:
  screenwash --party
  screenwash --party --interval 500ms
  screenwash --black-white
  screenwash --black-white --interval 1.5s
  screenwash --black-white --strobe --interval 100ms
  screenwash --police --interval 180ms
  screenwash --sunset --interval 2s
  screenwash --theme ocean --smooth
  screenwash --party --colors red,cyan,#ff00aa
  screenwash red
  screenwash \"#ff0088\" --brightness 0.7"
)]
struct Cli {
    /// Solid color to display (name, #hex, or r,g,b)
    color: Option<String>,

    /// Cycle through vibrant party colors (default palette)
    #[arg(long, conflicts_with_all = ["rainbow", "random"])]
    party: bool,

    /// Smoothly cycle through the full rainbow hue spectrum
    #[arg(long, alias = "fade", conflicts_with_all = ["party", "strobe", "random"])]
    rainbow: bool,

    /// Flash colors rapidly (WARNING: may affect photosensitive viewers)
    #[arg(long, conflicts_with_all = ["rainbow", "random"])]
    strobe: bool,

    /// Display random vibrant colors
    #[arg(long, conflicts_with_all = ["party", "rainbow", "strobe"])]
    random: bool,

    /// Black and white preset
    #[arg(long, alias = "bw", group = "preset")]
    black_white: bool,

    /// Electric UV neon preset
    #[arg(long, group = "preset")]
    neon: bool,

    /// Flame red, orange, and amber preset
    #[arg(long, alias = "warm", group = "preset")]
    fire: bool,

    /// Deep sea blue to turquoise preset
    #[arg(long, alias = "cool", group = "preset")]
    ocean: bool,

    /// Warm coral, gold, and twilight violet preset
    #[arg(long, group = "preset")]
    sunset: bool,

    /// Calm pine, moss, and sunlit green preset
    #[arg(long, group = "preset")]
    forest: bool,

    /// Soft pastel room light preset
    #[arg(long, group = "preset")]
    pastel: bool,

    /// Alternating red and blue police-light preset
    #[arg(long, group = "preset")]
    police: bool,

    /// High-contrast cyberpunk preset
    #[arg(long, group = "preset")]
    cyberpunk: bool,

    /// Warm candle-like ambient preset
    #[arg(long, group = "preset")]
    candle: bool,

    /// 80s synthwave retro preset
    #[arg(long, group = "preset")]
    retro: bool,

    /// Select a built-in color theme by name (use --list-themes to see all)
    #[arg(long, value_name = "NAME", group = "preset")]
    theme: Option<String>,

    /// Custom comma-separated palette (e.g. red,blue,#00ff88)
    #[arg(long, value_name = "LIST")]
    colors: Option<String>,

    /// Color change duration (e.g. 300, 250ms, 1.5s, 1m). Defaults depend on mode/theme
    #[arg(
        long,
        short = 'i',
        visible_aliases = ["delay", "every", "time"],
        value_name = "DURATION"
    )]
    interval: Option<String>,

    /// Smoothly blend between colors in party/random modes
    #[arg(long)]
    smooth: bool,

    /// Brightness multiplier from 0.05 to 1.0
    #[arg(long, short = 'b', default_value_t = 1.0, value_name = "LEVEL")]
    brightness: f32,

    /// Start in a resizable window instead of fullscreen
    #[arg(long, short = 'w')]
    windowed: bool,

    /// Target monitor index for fullscreen mode (0-based)
    #[arg(long, short = 'm', value_name = "INDEX")]
    monitor: Option<usize>,

    /// Maximum frame rate (1-240)
    #[arg(long, default_value_t = 60, value_name = "FPS")]
    fps: u32,

    /// List all built-in named colors and exit
    #[arg(long)]
    list_colors: bool,

    /// List all built-in color themes/presets and exit
    #[arg(long)]
    list_themes: bool,
}

impl Cli {
    fn selected_theme_name(&self) -> Option<&str> {
        let flags = [
            (self.black_white, "black-white"),
            (self.neon, "neon"),
            (self.fire, "fire"),
            (self.ocean, "ocean"),
            (self.sunset, "sunset"),
            (self.forest, "forest"),
            (self.pastel, "pastel"),
            (self.police, "police"),
            (self.cyberpunk, "cyberpunk"),
            (self.candle, "candle"),
            (self.retro, "retro"),
        ];

        flags
            .into_iter()
            .find_map(|(enabled, name)| enabled.then_some(name))
            .or(self.theme.as_deref())
    }
}

fn build_config(cli: &Cli) -> Result<AppConfig, String> {
    if !(0.05..=1.0).contains(&cli.brightness) {
        return Err("--brightness must be between 0.05 and 1.0".to_string());
    }

    let parsed_interval = cli
        .interval
        .as_deref()
        .map(parse_duration_ms)
        .transpose()?;

    let selected_theme = match cli.selected_theme_name() {
        Some(name) => Some(find_theme(name).ok_or_else(|| {
            format!("unknown theme '{name}'. Run with --list-themes to see available themes.")
        })?),
        None => None,
    };

    let raw_palette = match cli.colors.as_deref() {
        Some(list) => parse_palette(list)?,
        None => match selected_theme {
            Some(theme) => theme.colors.to_vec(),
            None if cli.strobe => vec![Rgb::WHITE],
            None => DEFAULT_PARTY_PALETTE.to_vec(),
        },
    };

    let (mode, solid_color, theme_name) = if cli.rainbow {
        (Mode::Rainbow, Rgb::WHITE, None)
    } else if cli.strobe {
        (
            Mode::Strobe,
            Rgb::WHITE,
            selected_theme.map(|t| t.name.to_string()),
        )
    } else if cli.random {
        (Mode::Random, Rgb::WHITE, None)
    } else if cli.party || selected_theme.is_some() || cli.colors.is_some() {
        let name = if cli.colors.is_some() {
            None
        } else {
            Some(selected_theme.map_or("party", |t| t.name).to_string())
        };
        (Mode::Party, Rgb::WHITE, name)
    } else if let Some(ref raw_color) = cli.color {
        (Mode::Solid, parse_color(raw_color)?, None)
    } else {
        (Mode::Rainbow, Rgb::WHITE, None)
    };

    // Strip black when explicitly combining --strobe with palettes like --black-white
    // so flashing alternates evenly between lit and dark frames.
    let palette = if mode == Mode::Strobe {
        let non_black: Vec<Rgb> = raw_palette
            .iter()
            .copied()
            .filter(|c| *c != Rgb::BLACK)
            .collect();
        if non_black.is_empty() {
            raw_palette
        } else {
            non_black
        }
    } else {
        raw_palette
    };

    let interval_ms = parsed_interval.unwrap_or_else(|| {
        if mode == Mode::Party {
            selected_theme.map_or_else(|| mode.default_interval_ms(), |t| t.default_interval_ms)
        } else {
            mode.default_interval_ms()
        }
    });

    let smooth = cli.smooth
        || (mode == Mode::Party
            && cli.colors.is_none()
            && selected_theme.is_some_and(|t| t.default_smooth));

    if mode == Mode::Strobe || selected_theme.is_some_and(|t| t.name == "police") {
        eprintln!(
            "WARNING: rapid flashing colors may trigger discomfort or seizures in photosensitive viewers. Press Esc or q to exit."
        );
    }

    Ok(AppConfig {
        mode,
        theme_name,
        palette,
        solid_color,
        interval_ms,
        brightness: cli.brightness,
        smooth,
        windowed: cli.windowed,
        monitor_index: cli.monitor,
        fps: cli.fps,
    })
}

fn print_colors() {
    for (name, rgb) in NAMED_COLORS {
        println!("{name:<12} {rgb}");
    }
}

fn print_themes() {
    for theme in THEMES {
        let swatches: Vec<String> = theme.colors.iter().map(ToString::to_string).collect();
        let style = if theme.default_smooth {
            "smooth"
        } else {
            "step"
        };
        println!(
            "{:<12} {:>4}ms  {:<6}  {}  [{}]",
            theme.name,
            theme.default_interval_ms,
            style,
            theme.description,
            swatches.join(", ")
        );
    }
}

fn main() {
    let cli = Cli::parse();

    if cli.list_colors {
        print_colors();
        return;
    }

    if cli.list_themes {
        print_themes();
        return;
    }

    let config = match build_config(&cli) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(2);
        }
    };

    if let Err(err) = window::run(config) {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}
