use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::monitor::MonitorHandle;
use winit::window::{Fullscreen, Window, WindowId};

use crate::app::{AppConfig, AppState, Mode};

type OwnedSurface = Surface<Arc<Window>, Arc<Window>>;

const DOUBLE_CLICK_WINDOW: Duration = Duration::from_millis(350);

/// Opens the native window and runs the color event loop until the user quits.
pub fn run(config: AppConfig) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| format!("failed to create event loop: {e}"))?;
    let mut app = ColorWindowApp::new(config);
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("event loop error: {e}"))?;

    match app.init_error {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

struct ColorWindowApp {
    state: AppState,
    start_windowed: bool,
    monitor_index: Option<usize>,
    frame_interval: Duration,
    window: Option<Arc<Window>>,
    surface: Option<OwnedSurface>,
    is_fullscreen: bool,
    last_click: Option<Instant>,
    last_size: (u32, u32),
    last_pixel: Option<u32>,
    next_frame_at: Instant,
    init_error: Option<String>,
}

impl ColorWindowApp {
    fn new(config: AppConfig) -> Self {
        let fps = config.fps.clamp(1, 240);
        let frame_interval = Duration::from_secs_f64(1.0 / fps as f64);
        let start_windowed = config.windowed;
        let monitor_index = config.monitor_index;
        let state = AppState::new(config);

        Self {
            state,
            start_windowed,
            monitor_index,
            frame_interval,
            window: None,
            surface: None,
            is_fullscreen: !start_windowed,
            last_click: None,
            last_size: (0, 0),
            last_pixel: None,
            next_frame_at: Instant::now(),
            init_error: None,
        }
    }

    fn select_monitor(&self, event_loop: &ActiveEventLoop) -> Option<MonitorHandle> {
        let Some(idx) = self.monitor_index else {
            return event_loop.primary_monitor();
        };

        let monitors: Vec<_> = event_loop.available_monitors().collect();
        if let Some(monitor) = monitors.get(idx).cloned() {
            return Some(monitor);
        }

        eprintln!(
            "warning: monitor index {idx} not found ({} available); using primary monitor",
            monitors.len()
        );
        event_loop.primary_monitor()
    }

    fn update_title(&self) {
        if let Some(window) = &self.window {
            window.set_title(&self.state.window_title());
        }
    }

    fn toggle_fullscreen(&mut self) {
        if let Some(window) = &self.window {
            if self.is_fullscreen {
                window.set_fullscreen(None);
                window.set_cursor_visible(true);
                self.is_fullscreen = false;
            } else {
                let monitor = window
                    .current_monitor()
                    .or_else(|| window.primary_monitor());
                window.set_fullscreen(Some(Fullscreen::Borderless(monitor)));
                window.set_cursor_visible(false);
                self.is_fullscreen = true;
            }
        }
    }

    fn render(&mut self, force: bool) {
        let (Some(window), Some(surface)) = (&self.window, &mut self.surface) else {
            return;
        };

        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }

        let resized = (size.width, size.height) != self.last_size;
        if resized
            && let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        {
            if let Err(err) = surface.resize(w, h) {
                eprintln!("warning: failed to resize surface: {err}");
                return;
            }
            self.last_size = (size.width, size.height);
        }

        let now = Instant::now();
        self.state.update(now);
        let pixel = self.state.current_color(now).to_pixel();

        if !force && !resized && self.last_pixel == Some(pixel) {
            return;
        }

        match surface.buffer_mut() {
            Ok(mut buffer) => {
                buffer.fill(pixel);
                if let Err(err) = buffer.present() {
                    eprintln!("warning: failed to present frame: {err}");
                } else {
                    self.last_pixel = Some(pixel);
                }
            }
            Err(err) => {
                eprintln!("warning: failed to acquire buffer: {err}");
            }
        }
    }

    fn handle_key(&mut self, event_loop: &ActiveEventLoop, key: Key, is_repeat: bool) {
        let mut title_changed = false;
        let mut needs_redraw = false;

        match key {
            Key::Named(NamedKey::Escape) => event_loop.exit(),
            Key::Character(ref c) if c.eq_ignore_ascii_case("q") => event_loop.exit(),
            Key::Named(NamedKey::Space) if !is_repeat => {
                self.state.toggle_pause();
                title_changed = true;
                needs_redraw = true;
            }
            Key::Named(NamedKey::F11) if !is_repeat => self.toggle_fullscreen(),
            Key::Character(ref c) if c.eq_ignore_ascii_case("f") && !is_repeat => {
                self.toggle_fullscreen();
            }
            Key::Character(ref c) if c.eq_ignore_ascii_case("s") && !is_repeat => {
                self.state.toggle_smooth();
                title_changed = true;
                needs_redraw = true;
            }
            Key::Character(ref c) if c.eq_ignore_ascii_case("t") && !is_repeat => {
                self.state.next_theme();
                title_changed = true;
                needs_redraw = true;
            }
            Key::Named(NamedKey::ArrowRight) => {
                self.state.next_color();
                title_changed = true;
                needs_redraw = true;
            }
            Key::Named(NamedKey::ArrowLeft) => {
                self.state.prev_color();
                title_changed = true;
                needs_redraw = true;
            }
            Key::Named(NamedKey::ArrowUp) => {
                self.state.faster();
                title_changed = true;
            }
            Key::Named(NamedKey::ArrowDown) => {
                self.state.slower();
                title_changed = true;
            }
            Key::Character(ref c) if matches!(c.as_str(), "+" | "=") => {
                self.state.brighten();
                title_changed = true;
                needs_redraw = true;
            }
            Key::Character(ref c) if matches!(c.as_str(), "-" | "_") => {
                self.state.dim();
                title_changed = true;
                needs_redraw = true;
            }
            Key::Character(ref c) if matches!(c.as_str(), "1" | "2" | "3" | "4") => {
                let mode = match c.as_str() {
                    "1" => Mode::Party,
                    "2" => Mode::Rainbow,
                    "3" => Mode::Strobe,
                    _ => Mode::Random,
                };
                self.state.set_mode(mode);
                title_changed = true;
                needs_redraw = true;
            }
            _ => {}
        }

        if title_changed {
            self.update_title();
        }
        if needs_redraw {
            self.render(true);
        }
    }

    fn handle_left_click(&mut self) {
        let now = Instant::now();
        if self
            .last_click
            .is_some_and(|prev| now.duration_since(prev) <= DOUBLE_CLICK_WINDOW)
        {
            self.toggle_fullscreen();
            self.last_click = None;
        } else {
            self.last_click = Some(now);
        }
    }
}

impl ApplicationHandler for ColorWindowApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let monitor = self.select_monitor(event_loop);
        let mut attrs = Window::default_attributes()
            .with_title("screenwash")
            .with_inner_size(LogicalSize::new(960.0, 600.0));

        if !self.start_windowed {
            attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(monitor)));
        }

        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(err) => {
                self.init_error = Some(format!("failed to create window: {err}"));
                event_loop.exit();
                return;
            }
        };

        if !self.start_windowed {
            window.set_cursor_visible(false);
        }

        let context = match Context::new(window.clone()) {
            Ok(ctx) => ctx,
            Err(err) => {
                self.init_error = Some(format!("failed to create graphics context: {err}"));
                event_loop.exit();
                return;
            }
        };

        let surface = match Surface::new(&context, window.clone()) {
            Ok(s) => s,
            Err(err) => {
                self.init_error = Some(format!("failed to create rendering surface: {err}"));
                event_loop.exit();
                return;
            }
        };

        self.window = Some(window);
        self.surface = Some(surface);
        self.next_frame_at = Instant::now();
        self.update_title();
        self.render(true);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self.window.as_ref().map(|w| w.id()) != Some(window_id) {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => self.render(true),
            WindowEvent::RedrawRequested => self.render(false),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.handle_key(event_loop, event.logical_key, event.repeat);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => self.handle_left_click(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.init_error.is_some() {
            event_loop.exit();
            return;
        }

        if self.state.paused || self.state.mode == Mode::Solid {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }

        let now = Instant::now();
        if now >= self.next_frame_at {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
            self.next_frame_at = now + self.frame_interval;
        }

        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame_at));
    }
}
