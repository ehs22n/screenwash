use std::time::{Duration, Instant};

use screenwash::app::{AppConfig, AppState, Mode};
use screenwash::color::Rgb;

#[test]
fn party_cycles_through_palette() {
    let t0 = Instant::now();
    let cfg = AppConfig {
        mode: Mode::Party,
        palette: vec![
            Rgb::new(255, 0, 0),
            Rgb::new(0, 255, 0),
            Rgb::new(0, 0, 255),
        ],
        interval_ms: 100,
        ..Default::default()
    };
    let mut state = AppState::new_at(cfg, t0);
    assert_eq!(state.current_color(t0), Rgb::new(255, 0, 0));

    let t1 = t0 + Duration::from_millis(120);
    state.update(t1);
    assert_eq!(state.current_color(t1), Rgb::new(0, 255, 0));

    let t2 = t0 + Duration::from_millis(240);
    state.update(t2);
    assert_eq!(state.current_color(t2), Rgb::new(0, 0, 255));

    let t3 = t0 + Duration::from_millis(360);
    state.update(t3);
    assert_eq!(state.current_color(t3), Rgb::new(255, 0, 0));
}

#[test]
fn party_smooth_blends_between_adjacent_colors() {
    let t0 = Instant::now();
    let cfg = AppConfig {
        mode: Mode::Party,
        palette: vec![Rgb::BLACK, Rgb::WHITE],
        interval_ms: 100,
        smooth: true,
        ..Default::default()
    };
    let state = AppState::new_at(cfg, t0);
    let mid = state.current_color(t0 + Duration::from_millis(50));
    assert_eq!(mid, Rgb::new(128, 128, 128));
}

#[test]
fn rainbow_advances_hue_smoothly() {
    let t0 = Instant::now();
    let cfg = AppConfig {
        mode: Mode::Rainbow,
        interval_ms: 100, // full cycle = 1200ms
        ..Default::default()
    };
    let mut state = AppState::new_at(cfg, t0);
    assert_eq!(state.current_color(t0), Rgb::new(255, 0, 0));

    // One-third of the cycle (~120 deg) should land on pure green.
    let t1 = t0 + Duration::from_millis(400);
    state.update(t1);
    assert_eq!(state.current_color(t1), Rgb::new(0, 255, 0));
}

#[test]
fn pause_freezes_color_changes() {
    let t0 = Instant::now();
    let cfg = AppConfig {
        mode: Mode::Party,
        palette: vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)],
        interval_ms: 50,
        ..Default::default()
    };
    let mut state = AppState::new_at(cfg, t0);
    state.toggle_pause();
    let later = t0 + Duration::from_secs(10);
    state.update(later);
    assert_eq!(state.current_color(later), Rgb::new(255, 0, 0));
}

#[test]
fn strobe_alternates_with_black() {
    let t0 = Instant::now();
    let cfg = AppConfig {
        mode: Mode::Strobe,
        palette: vec![Rgb::WHITE],
        interval_ms: 50,
        ..Default::default()
    };
    let mut state = AppState::new_at(cfg, t0);
    assert_eq!(state.current_color(t0), Rgb::WHITE);

    let t1 = t0 + Duration::from_millis(60);
    state.update(t1);
    assert_eq!(state.current_color(t1), Rgb::BLACK);

    let t2 = t0 + Duration::from_millis(120);
    state.update(t2);
    assert_eq!(state.current_color(t2), Rgb::WHITE);
}

#[test]
fn next_and_prev_color_wrap_around() {
    let mut state = AppState::new(AppConfig {
        mode: Mode::Party,
        palette: vec![Rgb::new(255, 0, 0), Rgb::new(0, 255, 0)],
        ..Default::default()
    });
    assert_eq!(state.palette_index, 0);
    state.prev_color();
    assert_eq!(state.palette_index, 1);
    state.next_color();
    assert_eq!(state.palette_index, 0);
}

#[test]
fn brightness_and_speed_are_clamped() {
    let mut state = AppState::new(AppConfig::default());
    for _ in 0..20 {
        state.dim();
        state.faster();
    }
    assert!((state.brightness - 0.05).abs() < 1e-4);
    assert_eq!(state.interval, Duration::from_millis(25));

    for _ in 0..40 {
        state.brighten();
        state.slower();
    }
    assert!((state.brightness - 1.0).abs() < 1e-4);
    assert!(state.interval <= Duration::from_millis(60_000));
}

#[test]
fn next_theme_cycles_builtin_themes() {
    let mut state = AppState::new(AppConfig::default());
    assert_eq!(state.theme_name.as_deref(), Some("party"));
    state.next_theme();
    assert_eq!(state.theme_name.as_deref(), Some("black-white"));
    assert_eq!(state.palette.len(), 2);
    assert_eq!(state.mode, Mode::Party);
}

#[test]
fn window_title_reflects_mode_theme_and_pause() {
    let mut state = AppState::new(AppConfig {
        mode: Mode::Party,
        theme_name: Some("sunset".to_string()),
        interval_ms: 1200,
        brightness: 0.75,
        smooth: true,
        ..Default::default()
    });
    assert_eq!(
        state.window_title(),
        "screenwash — party [sunset] smooth (1200ms, 75%)"
    );

    state.toggle_pause();
    assert!(state.window_title().contains("[PAUSED]"));
}
