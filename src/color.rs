use std::fmt;

/// An 8-bit RGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const WHITE: Self = Self::new(255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Scales all channels by `brightness`, clamped to `[0.0, 1.0]`.
    pub fn scaled(self, brightness: f32) -> Self {
        let factor = brightness.clamp(0.0, 1.0);
        Self {
            r: (self.r as f32 * factor).round() as u8,
            g: (self.g as f32 * factor).round() as u8,
            b: (self.b as f32 * factor).round() as u8,
        }
    }

    /// Linearly interpolates between `self` and `other` for `t` in `[0.0, 1.0]`.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| -> u8 { (a as f32 + (b as f32 - a as f32) * t).round() as u8 };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
        }
    }

    /// Packs the color as `0x00RRGGBB` for `softbuffer`.
    pub const fn to_pixel(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    /// Converts HSV (`h` in `[0, 360)`, `s` and `v` in `[0, 1]`) to RGB.
    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = h.rem_euclid(360.0);
        let s = s.clamp(0.0, 1.0);
        let v = v.clamp(0.0, 1.0);

        let c = v * s;
        let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
        let m = v - c;

        let (r1, g1, b1) = match h as u32 {
            0..=59 => (c, x, 0.0),
            60..=119 => (x, c, 0.0),
            120..=179 => (0.0, c, x),
            180..=239 => (0.0, x, c),
            240..=299 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };

        Self {
            r: ((r1 + m) * 255.0).round() as u8,
            g: ((g1 + m) * 255.0).round() as u8,
            b: ((b1 + m) * 255.0).round() as u8,
        }
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// Built-in color names accepted by the CLI.
pub const NAMED_COLORS: &[(&str, Rgb)] = &[
    ("red", Rgb::new(255, 0, 0)),
    ("green", Rgb::new(0, 255, 0)),
    ("blue", Rgb::new(0, 0, 255)),
    ("white", Rgb::WHITE),
    ("black", Rgb::BLACK),
    ("yellow", Rgb::new(255, 255, 0)),
    ("cyan", Rgb::new(0, 255, 255)),
    ("aqua", Rgb::new(0, 255, 255)),
    ("magenta", Rgb::new(255, 0, 255)),
    ("fuchsia", Rgb::new(255, 0, 255)),
    ("orange", Rgb::new(255, 165, 0)),
    ("pink", Rgb::new(255, 105, 180)),
    ("hotpink", Rgb::new(255, 20, 147)),
    ("purple", Rgb::new(148, 0, 211)),
    ("violet", Rgb::new(238, 130, 238)),
    ("indigo", Rgb::new(75, 0, 130)),
    ("lime", Rgb::new(50, 205, 50)),
    ("teal", Rgb::new(0, 128, 128)),
    ("turquoise", Rgb::new(64, 224, 208)),
    ("gold", Rgb::new(255, 215, 0)),
    ("coral", Rgb::new(255, 127, 80)),
    ("crimson", Rgb::new(220, 20, 60)),
    ("navy", Rgb::new(0, 0, 128)),
    ("sky", Rgb::new(0, 191, 255)),
    ("gray", Rgb::new(128, 128, 128)),
    ("grey", Rgb::new(128, 128, 128)),
    ("warm", Rgb::new(255, 180, 107)),
    ("cool", Rgb::new(200, 225, 255)),
    ("amber", Rgb::new(255, 191, 0)),
    ("emerald", Rgb::new(0, 201, 87)),
    ("mint", Rgb::new(152, 255, 152)),
    ("lavender", Rgb::new(200, 162, 255)),
    ("peach", Rgb::new(255, 203, 164)),
    ("rose", Rgb::new(255, 0, 127)),
    ("salmon", Rgb::new(250, 128, 114)),
    ("maroon", Rgb::new(128, 0, 0)),
    ("olive", Rgb::new(128, 128, 0)),
    ("silver", Rgb::new(192, 192, 192)),
    ("brown", Rgb::new(139, 69, 19)),
    ("chocolate", Rgb::new(210, 105, 30)),
    ("khaki", Rgb::new(240, 230, 140)),
    ("plum", Rgb::new(221, 160, 221)),
    ("orchid", Rgb::new(218, 112, 214)),
    ("chartreuse", Rgb::new(127, 255, 0)),
    ("beige", Rgb::new(245, 245, 220)),
    ("ivory", Rgb::new(255, 255, 240)),
    ("cream", Rgb::new(255, 253, 208)),
    ("slate", Rgb::new(112, 128, 144)),
    ("charcoal", Rgb::new(54, 69, 79)),
    ("bronze", Rgb::new(205, 127, 50)),
    ("copper", Rgb::new(184, 115, 51)),
    ("ice", Rgb::new(175, 238, 238)),
    ("cobalt", Rgb::new(0, 71, 171)),
    ("ruby", Rgb::new(224, 17, 95)),
    ("sapphire", Rgb::new(15, 82, 186)),
    ("scarlet", Rgb::new(255, 36, 0)),
];

pub const DEFAULT_PARTY_PALETTE: &[Rgb] = &[
    Rgb::new(255, 0, 85),
    Rgb::new(255, 115, 0),
    Rgb::new(255, 230, 0),
    Rgb::new(0, 255, 128),
    Rgb::new(0, 215, 255),
    Rgb::new(60, 80, 255),
    Rgb::new(185, 0, 255),
    Rgb::new(255, 0, 200),
];

pub const BLACK_WHITE_PALETTE: &[Rgb] = &[Rgb::BLACK, Rgb::WHITE];

pub const NEON_PALETTE: &[Rgb] = &[
    Rgb::new(255, 0, 128),
    Rgb::new(0, 255, 255),
    Rgb::new(180, 0, 255),
    Rgb::new(57, 255, 20),
    Rgb::new(255, 240, 0),
];

pub const FIRE_PALETTE: &[Rgb] = &[
    Rgb::new(255, 30, 0),
    Rgb::new(255, 100, 0),
    Rgb::new(255, 175, 0),
    Rgb::new(255, 220, 60),
    Rgb::new(190, 20, 0),
];

pub const OCEAN_PALETTE: &[Rgb] = &[
    Rgb::new(0, 32, 96),
    Rgb::new(0, 102, 204),
    Rgb::new(0, 180, 225),
    Rgb::new(0, 235, 210),
    Rgb::new(110, 255, 230),
];

pub const SUNSET_PALETTE: &[Rgb] = &[
    Rgb::new(255, 94, 98),
    Rgb::new(255, 153, 102),
    Rgb::new(255, 206, 115),
    Rgb::new(195, 70, 155),
    Rgb::new(75, 0, 130),
];

pub const FOREST_PALETTE: &[Rgb] = &[
    Rgb::new(15, 76, 35),
    Rgb::new(34, 139, 34),
    Rgb::new(50, 205, 50),
    Rgb::new(0, 180, 120),
    Rgb::new(144, 238, 144),
];

pub const PASTEL_PALETTE: &[Rgb] = &[
    Rgb::new(255, 179, 186),
    Rgb::new(255, 223, 186),
    Rgb::new(255, 255, 186),
    Rgb::new(186, 255, 201),
    Rgb::new(186, 225, 255),
    Rgb::new(220, 186, 255),
];

pub const POLICE_PALETTE: &[Rgb] = &[Rgb::new(255, 0, 0), Rgb::new(0, 40, 255)];

pub const CYBERPUNK_PALETTE: &[Rgb] = &[
    Rgb::new(255, 0, 110),
    Rgb::new(0, 245, 255),
    Rgb::new(255, 230, 0),
    Rgb::new(115, 0, 255),
];

pub const CANDLE_PALETTE: &[Rgb] = &[
    Rgb::new(255, 140, 20),
    Rgb::new(255, 170, 50),
    Rgb::new(225, 105, 10),
    Rgb::new(255, 190, 80),
];

pub const RETRO_PALETTE: &[Rgb] = &[
    Rgb::new(255, 41, 117),
    Rgb::new(140, 30, 255),
    Rgb::new(0, 210, 255),
    Rgb::new(255, 144, 31),
];

/// A built-in preset theme with its palette and default playback settings.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub description: &'static str,
    pub colors: &'static [Rgb],
    pub default_interval_ms: u64,
    pub default_smooth: bool,
}

pub const THEMES: &[Theme] = &[
    Theme {
        name: "party",
        description: "Vibrant neon party colors",
        colors: DEFAULT_PARTY_PALETTE,
        default_interval_ms: 350,
        default_smooth: false,
    },
    Theme {
        name: "black-white",
        description: "Pure black and white alternation",
        colors: BLACK_WHITE_PALETTE,
        default_interval_ms: 400,
        default_smooth: false,
    },
    Theme {
        name: "neon",
        description: "Electric UV neon palette",
        colors: NEON_PALETTE,
        default_interval_ms: 300,
        default_smooth: false,
    },
    Theme {
        name: "fire",
        description: "Flame red, orange, and amber glow",
        colors: FIRE_PALETTE,
        default_interval_ms: 500,
        default_smooth: true,
    },
    Theme {
        name: "ocean",
        description: "Deep sea blue to turquoise waves",
        colors: OCEAN_PALETTE,
        default_interval_ms: 900,
        default_smooth: true,
    },
    Theme {
        name: "sunset",
        description: "Warm coral, gold, and twilight violet",
        colors: SUNSET_PALETTE,
        default_interval_ms: 1200,
        default_smooth: true,
    },
    Theme {
        name: "forest",
        description: "Calm pine, moss, and sunlit green",
        colors: FOREST_PALETTE,
        default_interval_ms: 1000,
        default_smooth: true,
    },
    Theme {
        name: "pastel",
        description: "Soft pastel room light tones",
        colors: PASTEL_PALETTE,
        default_interval_ms: 1000,
        default_smooth: true,
    },
    Theme {
        name: "police",
        description: "Alternating red and blue flash",
        colors: POLICE_PALETTE,
        default_interval_ms: 200,
        default_smooth: false,
    },
    Theme {
        name: "cyberpunk",
        description: "High-contrast pink, cyan, yellow, indigo",
        colors: CYBERPUNK_PALETTE,
        default_interval_ms: 320,
        default_smooth: false,
    },
    Theme {
        name: "candle",
        description: "Warm ambient candle-like flicker",
        colors: CANDLE_PALETTE,
        default_interval_ms: 650,
        default_smooth: true,
    },
    Theme {
        name: "retro",
        description: "80s synthwave magenta, purple, and teal",
        colors: RETRO_PALETTE,
        default_interval_ms: 450,
        default_smooth: true,
    },
];

/// Minimum and maximum allowed color change interval in milliseconds.
pub const MIN_INTERVAL_MS: u64 = 20;
pub const MAX_INTERVAL_MS: u64 = 60_000;

/// Looks up a built-in theme by canonical name or common alias.
pub fn find_theme(name: &str) -> Option<&'static Theme> {
    let normalized = name.trim().to_ascii_lowercase().replace('_', "-");
    let canonical = match normalized.as_str() {
        "bw" | "b&w" | "mono" | "monochrome" => "black-white",
        "warm" | "flame" | "lava" => "fire",
        "cool" | "sea" | "water" => "ocean",
        "dusk" | "sunrise" => "sunset",
        "nature" | "green" => "forest",
        "soft" => "pastel",
        "siren" | "emergency" => "police",
        "cyber" => "cyberpunk",
        "synth" | "synthwave" => "retro",
        other => other,
    };
    THEMES.iter().find(|t| t.name == canonical)
}

/// Parses a human-friendly interval string into milliseconds.
/// Accepts bare milliseconds (`350`), `ms` (`250ms`), `s` (`1.5s`), or `m` (`1m`).
pub fn parse_duration_ms(input: &str) -> Result<u64, String> {
    let s = input.trim().to_ascii_lowercase();
    if s.is_empty() {
        return Err("interval value cannot be empty".to_string());
    }

    let ms_f64 = if let Some(val) = s.strip_suffix("ms") {
        val.trim()
            .parse::<f64>()
            .map_err(|_| format!("invalid millisecond interval '{input}'"))?
    } else if let Some(val) = s.strip_suffix('s') {
        val.trim()
            .parse::<f64>()
            .map_err(|_| format!("invalid second interval '{input}'"))?
            * 1000.0
    } else if let Some(val) = s.strip_suffix('m') {
        val.trim()
            .parse::<f64>()
            .map_err(|_| format!("invalid minute interval '{input}'"))?
            * 60_000.0
    } else {
        s.parse::<f64>()
            .map_err(|_| format!("invalid interval '{input}'. Examples: 300, 250ms, 1.5s, 2s"))?
    };

    if !ms_f64.is_finite() || ms_f64 <= 0.0 {
        return Err(format!("interval '{input}' must be a positive duration"));
    }

    Ok((ms_f64.round() as u64).clamp(MIN_INTERVAL_MS, MAX_INTERVAL_MS))
}

/// Parses a named color, `#rgb`, `#rrggbb`, bare 6-digit hex, or `r,g,b`.
pub fn parse_color(input: &str) -> Result<Rgb, String> {
    let s = input.trim().to_ascii_lowercase();
    if s.is_empty() {
        return Err("color value cannot be empty".to_string());
    }

    if let Some((_, rgb)) = NAMED_COLORS.iter().find(|(name, _)| *name == s) {
        return Ok(*rgb);
    }

    if let Some(hex) = s.strip_prefix('#') {
        return parse_hex(hex);
    }

    if s.contains(',') {
        return parse_rgb_triplet(input, &s);
    }

    if s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return parse_hex(&s);
    }

    Err(format!(
        "unknown color '{input}'. Try a name (e.g. red, cyan), hex (#ff0088), or RGB (255,0,136). Run with --list-colors to see all names."
    ))
}

/// Parses a comma-separated palette string (e.g. `"red,cyan,#ff00aa"`).
pub fn parse_palette(list: &str) -> Result<Vec<Rgb>, String> {
    let colors = list
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(parse_color)
        .collect::<Result<Vec<_>, _>>()?;

    if colors.is_empty() {
        return Err("color palette cannot be empty".to_string());
    }

    Ok(colors)
}

fn parse_rgb_triplet(original: &str, normalized: &str) -> Result<Rgb, String> {
    let parts: Vec<&str> = normalized.split(',').map(str::trim).collect();
    if parts.len() != 3 {
        return Err(format!(
            "invalid RGB color '{original}': expected r,g,b"
        ));
    }

    let parse_channel = |idx: usize, name: &str| -> Result<u8, String> {
        parts[idx]
            .parse::<u8>()
            .map_err(|_| format!("invalid {name} channel in '{original}'"))
    };

    Ok(Rgb::new(
        parse_channel(0, "red")?,
        parse_channel(1, "green")?,
        parse_channel(2, "blue")?,
    ))
}

fn parse_hex(hex: &str) -> Result<Rgb, String> {
    if !hex.is_ascii() {
        return Err(format!("invalid hex color '#{hex}'"));
    }

    match hex.len() {
        3 => {
            let expand = |i: usize| -> Result<u8, String> {
                let digit = u8::from_str_radix(&hex[i..i + 1], 16)
                    .map_err(|_| format!("invalid hex color '#{hex}'"))?;
                Ok(digit * 17)
            };
            Ok(Rgb::new(expand(0)?, expand(1)?, expand(2)?))
        }
        6 => {
            let byte = |start: usize| -> Result<u8, String> {
                u8::from_str_radix(&hex[start..start + 2], 16)
                    .map_err(|_| format!("invalid hex color '#{hex}'"))
            };
            Ok(Rgb::new(byte(0)?, byte(2)?, byte(4)?))
        }
        _ => Err(format!(
            "invalid hex color '#{hex}': expected 3 or 6 hex digits"
        )),
    }
}
