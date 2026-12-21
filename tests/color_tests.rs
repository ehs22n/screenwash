use screenwash::color::{
    MAX_INTERVAL_MS, MIN_INTERVAL_MS, Rgb, THEMES, find_theme, parse_color, parse_duration_ms,
    parse_palette,
};

#[test]
fn parses_named_and_case_insensitive_colors() {
    assert_eq!(parse_color("red").unwrap(), Rgb::new(255, 0, 0));
    assert_eq!(parse_color("  Cyan ").unwrap(), Rgb::new(0, 255, 255));
    assert_eq!(parse_color("MAGENTA").unwrap(), Rgb::new(255, 0, 255));
    assert_eq!(parse_color("emerald").unwrap(), Rgb::new(0, 201, 87));
    assert_eq!(parse_color("ruby").unwrap(), Rgb::new(224, 17, 95));
}

#[test]
fn parses_hex_colors_and_rejects_invalid_hex() {
    assert_eq!(parse_color("#f0a").unwrap(), Rgb::new(255, 0, 170));
    assert_eq!(parse_color("#1a2b3c").unwrap(), Rgb::new(0x1a, 0x2b, 0x3c));
    assert_eq!(parse_color("00ff88").unwrap(), Rgb::new(0, 255, 136));
    assert!(parse_color("#12345").is_err());
    assert!(parse_color("#ggg").is_err());
    assert!(parse_color("#اa").is_err());
}

#[test]
fn parses_rgb_triplets_and_rejects_out_of_range() {
    assert_eq!(parse_color("10, 20, 30").unwrap(), Rgb::new(10, 20, 30));
    assert!(parse_color("300,0,0").is_err());
    assert!(parse_color("10,20").is_err());
    assert!(parse_color("").is_err());
}

#[test]
fn parses_palettes_and_skips_empty_segments() {
    let palette = parse_palette("red, , #00ff88, 10,20,30").unwrap_err();
    assert!(palette.contains("10"));

    let valid = parse_palette("red, , #00ff88, cyan").unwrap();
    assert_eq!(
        valid,
        vec![
            Rgb::new(255, 0, 0),
            Rgb::new(0, 255, 136),
            Rgb::new(0, 255, 255),
        ]
    );
    assert!(parse_palette(" , , ").is_err());
}

#[test]
fn converts_hsv_primary_colors() {
    assert_eq!(Rgb::from_hsv(0.0, 1.0, 1.0), Rgb::new(255, 0, 0));
    assert_eq!(Rgb::from_hsv(120.0, 1.0, 1.0), Rgb::new(0, 255, 0));
    assert_eq!(Rgb::from_hsv(240.0, 1.0, 1.0), Rgb::new(0, 0, 255));
    assert_eq!(Rgb::from_hsv(360.0, 1.0, 1.0), Rgb::new(255, 0, 0));
}

#[test]
fn scales_lerps_formats_and_packs_pixels() {
    assert_eq!(Rgb::new(0x12, 0x34, 0x56).to_pixel(), 0x0012_3456);
    assert_eq!(Rgb::new(200, 100, 50).scaled(0.5), Rgb::new(100, 50, 25));
    assert_eq!(
        Rgb::new(0, 0, 0).lerp(Rgb::new(200, 100, 50), 0.5),
        Rgb::new(100, 50, 25)
    );
    assert_eq!(Rgb::new(255, 0, 170).to_string(), "#ff00aa");
}

#[test]
fn parses_duration_units_and_clamps() {
    assert_eq!(parse_duration_ms("350").unwrap(), 350);
    assert_eq!(parse_duration_ms("250ms").unwrap(), 250);
    assert_eq!(parse_duration_ms("1.5s").unwrap(), 1500);
    assert_eq!(parse_duration_ms("0.2s").unwrap(), 200);
    assert_eq!(parse_duration_ms("1m").unwrap(), MAX_INTERVAL_MS);
    assert_eq!(parse_duration_ms("5ms").unwrap(), MIN_INTERVAL_MS);
    assert!(parse_duration_ms("0s").is_err());
    assert!(parse_duration_ms("-1s").is_err());
    assert!(parse_duration_ms("abc").is_err());
}

#[test]
fn finds_all_themes_and_aliases() {
    assert_eq!(THEMES.len(), 12);
    assert_eq!(find_theme("black-white").unwrap().colors.len(), 2);
    assert_eq!(find_theme("bw").unwrap().name, "black-white");
    assert_eq!(find_theme("monochrome").unwrap().name, "black-white");
    assert_eq!(find_theme("police").unwrap().name, "police");
    assert_eq!(find_theme("warm").unwrap().name, "fire");
    assert_eq!(find_theme("cool").unwrap().name, "ocean");
    assert_eq!(find_theme("synthwave").unwrap().name, "retro");
    assert!(find_theme("does-not-exist").is_none());
}
