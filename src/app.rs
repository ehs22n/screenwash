use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::color::{DEFAULT_PARTY_PALETTE, MAX_INTERVAL_MS, MIN_INTERVAL_MS, Rgb, THEMES};

const MIN_BRIGHTNESS: f32 = 0.05;
const MAX_BRIGHTNESS: f32 = 1.0;
const BRIGHTNESS_STEP: f32 = 0.1;
const MIN_INTERACTIVE_INTERVAL_MS: u64 = 25;

/// Active playback mode for the color window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Solid,
    Party,
    Rainbow,
    Strobe,
    Random,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Party => "party",
            Self::Rainbow => "rainbow",
            Self::Strobe => "strobe",
            Self::Random => "random",
        }
    }

    pub fn default_interval_ms(self) -> u64 {
        match self {
            Self::Solid => 500,
            Self::Party => 350,
            Self::Rainbow => 300,
            Self::Strobe => 120,
            Self::Random => 450,
        }
    }
}

/// Configuration used to initialize [`AppState`] and the window loop.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub mode: Mode,
    pub theme_name: Option<String>,
    pub palette: Vec<Rgb>,
    pub solid_color: Rgb,
    pub interval_ms: u64,
    pub brightness: f32,
    pub smooth: bool,
    pub windowed: bool,
    pub monitor_index: Option<usize>,
    pub fps: u32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            mode: Mode::Party,
            theme_name: Some("party".to_string()),
            palette: DEFAULT_PARTY_PALETTE.to_vec(),
            solid_color: Rgb::WHITE,
            interval_ms: Mode::Party.default_interval_ms(),
            brightness: MAX_BRIGHTNESS,
            smooth: false,
            windowed: false,
            monitor_index: None,
            fps: 60,
        }
    }
}

/// Lightweight xorshift64 PRNG so the project avoids an external `rand` dependency.
#[derive(Debug, Clone)]
struct Rng(u64);

impl Rng {
    fn from_clock() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let seed = if nanos == 0 {
            0x9e37_79b9_7f4a_7c15
        } else {
            nanos
        };
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

/// Pure, display-independent state machine driving color transitions.
#[derive(Debug, Clone)]
pub struct AppState {
    pub mode: Mode,
    pub theme_name: Option<String>,
    pub palette: Vec<Rgb>,
    pub palette_index: usize,
    pub solid_color: Rgb,
    pub interval: Duration,
    pub brightness: f32,
    pub smooth: bool,
    pub paused: bool,
    theme_index: Option<usize>,
    hue: f32,
    strobe_on: bool,
    current_random: Rgb,
    next_random: Rgb,
    last_step: Instant,
    last_frame: Instant,
    rng: Rng,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self::new_at(config, Instant::now())
    }

    /// Creates a new state anchored at an explicit timestamp (useful for deterministic tests).
    pub fn new_at(config: AppConfig, now: Instant) -> Self {
        let palette = if config.palette.is_empty() {
            DEFAULT_PARTY_PALETTE.to_vec()
        } else {
            config.palette
        };
        let theme_index = config
            .theme_name
            .as_deref()
            .and_then(|name| THEMES.iter().position(|t| t.name == name));
        let mut rng = Rng::from_clock();
        let current_random = Self::vibrant_random(&mut rng);
        let next_random = Self::vibrant_random(&mut rng);

        Self {
            mode: config.mode,
            theme_name: config.theme_name,
            palette,
            palette_index: 0,
            solid_color: config.solid_color,
            interval: Duration::from_millis(
                config.interval_ms.clamp(MIN_INTERVAL_MS, MAX_INTERVAL_MS),
            ),
            brightness: config.brightness.clamp(MIN_BRIGHTNESS, MAX_BRIGHTNESS),
            smooth: config.smooth,
            paused: false,
            theme_index,
            hue: 0.0,
            strobe_on: true,
            current_random,
            next_random,
            last_step: now,
            last_frame: now,
            rng,
        }
    }

    /// Advances the animation state to `now`.
    pub fn update(&mut self, now: Instant) {
        let dt = now.saturating_duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;

        if self.paused {
            return;
        }

        match self.mode {
            Mode::Solid => {}
            Mode::Rainbow => {
                // One full 360-degree hue cycle takes `interval * 12` (3.6s at 300ms).
                let cycle_secs = (self.interval.as_secs_f32() * 12.0).max(0.4);
                let deg_per_sec = 360.0 / cycle_secs;
                self.hue = (self.hue + deg_per_sec * dt).rem_euclid(360.0);
            }
            Mode::Party | Mode::Strobe | Mode::Random => {
                if now.saturating_duration_since(self.last_step) >= self.interval {
                    self.advance_step(now);
                }
            }
        }
    }

    /// Computes the brightness-adjusted color to display at `now`.
    pub fn current_color(&self, now: Instant) -> Rgb {
        let base = match self.mode {
            Mode::Solid => self.solid_color,
            Mode::Rainbow => Rgb::from_hsv(self.hue, 1.0, 1.0),
            Mode::Strobe => {
                if self.strobe_on {
                    self.palette[self.palette_index % self.palette.len()]
                } else {
                    Rgb::BLACK
                }
            }
            Mode::Party => {
                let curr = self.palette[self.palette_index % self.palette.len()];
                if self.smooth && self.palette.len() > 1 {
                    let next = self.palette[(self.palette_index + 1) % self.palette.len()];
                    let t = self.step_progress(now);
                    curr.lerp(next, t)
                } else {
                    curr
                }
            }
            Mode::Random => {
                if self.smooth {
                    let t = self.step_progress(now);
                    self.current_random.lerp(self.next_random, t)
                } else {
                    self.current_random
                }
            }
        };

        base.scaled(self.brightness)
    }

    /// Formats the window title reflecting the current mode, theme, speed, and brightness.
    pub fn window_title(&self) -> String {
        let theme = self
            .theme_name
            .as_deref()
            .filter(|name| *name != self.mode.name())
            .map(|name| format!(" [{name}]"))
            .unwrap_or_default();
        let smooth = if self.smooth && matches!(self.mode, Mode::Party | Mode::Random) {
            " smooth"
        } else {
            ""
        };
        let status = if self.paused { " [PAUSED]" } else { "" };

        format!(
            "screenwash — {}{}{}{} ({}ms, {}%)",
            self.mode.name(),
            theme,
            smooth,
            status,
            self.interval.as_millis(),
            (self.brightness * 100.0).round() as u32
        )
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.reset_clocks(Instant::now());
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.paused = false;
        self.interval = Duration::from_millis(mode.default_interval_ms());
        self.reset_clocks(Instant::now());
    }

    pub fn toggle_smooth(&mut self) {
        self.smooth = !self.smooth;
    }

    pub fn next_theme(&mut self) {
        let next_idx = match self.theme_index {
            Some(i) => (i + 1) % THEMES.len(),
            None => 0,
        };
        let theme = &THEMES[next_idx];
        self.theme_index = Some(next_idx);
        self.theme_name = Some(theme.name.to_string());
        self.palette = theme.colors.to_vec();
        self.palette_index = 0;
        self.mode = Mode::Party;
        self.smooth = theme.default_smooth;
        self.interval = Duration::from_millis(theme.default_interval_ms);
        self.paused = false;
        self.reset_clocks(Instant::now());
    }

    pub fn next_color(&mut self) {
        self.step_color(true);
    }

    pub fn prev_color(&mut self) {
        self.step_color(false);
    }

    pub fn faster(&mut self) {
        self.scale_interval(0.75);
    }

    pub fn slower(&mut self) {
        self.scale_interval(1.33);
    }

    pub fn brighten(&mut self) {
        self.brightness = (self.brightness + BRIGHTNESS_STEP).min(MAX_BRIGHTNESS);
    }

    pub fn dim(&mut self) {
        self.brightness = (self.brightness - BRIGHTNESS_STEP).max(MIN_BRIGHTNESS);
    }

    fn step_color(&mut self, forward: bool) {
        let now = Instant::now();
        let len = self.palette.len();
        let shift = |idx: usize| -> usize {
            if forward {
                (idx + 1) % len
            } else {
                (idx + len - 1) % len
            }
        };

        match self.mode {
            Mode::Rainbow => {
                let delta = if forward { 30.0 } else { -30.0 };
                self.hue = (self.hue + delta).rem_euclid(360.0);
            }
            Mode::Random => {
                if forward {
                    self.current_random = self.next_random;
                } else {
                    self.current_random = Self::vibrant_random(&mut self.rng);
                }
                self.next_random = Self::vibrant_random(&mut self.rng);
                self.last_step = now;
            }
            Mode::Solid => {
                self.mode = Mode::Party;
                self.palette_index = shift(self.palette_index);
                self.last_step = now;
            }
            Mode::Party | Mode::Strobe => {
                self.palette_index = shift(self.palette_index);
                self.strobe_on = true;
                self.last_step = now;
            }
        }
    }

    fn scale_interval(&mut self, factor: f64) {
        let ms = (self.interval.as_millis() as f64 * factor).round() as u64;
        self.interval =
            Duration::from_millis(ms.clamp(MIN_INTERACTIVE_INTERVAL_MS, MAX_INTERVAL_MS));
    }

    fn step_progress(&self, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.last_step).as_secs_f32();
        (elapsed / self.interval.as_secs_f32()).clamp(0.0, 1.0)
    }

    fn reset_clocks(&mut self, now: Instant) {
        self.last_step = now;
        self.last_frame = now;
    }

    fn vibrant_random(rng: &mut Rng) -> Rgb {
        let hue = rng.next_f32() * 360.0;
        let sat = 0.85 + rng.next_f32() * 0.15;
        Rgb::from_hsv(hue, sat, 1.0)
    }

    fn advance_step(&mut self, now: Instant) {
        match self.mode {
            Mode::Party => {
                self.palette_index = (self.palette_index + 1) % self.palette.len();
            }
            Mode::Strobe => {
                self.strobe_on = !self.strobe_on;
                if self.strobe_on {
                    self.palette_index = (self.palette_index + 1) % self.palette.len();
                }
            }
            Mode::Random => {
                self.current_random = self.next_random;
                self.next_random = Self::vibrant_random(&mut self.rng);
            }
            Mode::Solid | Mode::Rainbow => {}
        }
        self.last_step = now;
    }
}
