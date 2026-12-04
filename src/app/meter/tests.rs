use super::{MeterSurface, UsageLevel, contrast_ratio, meter_colors, meter_outline, opaque_over};
use cosmic::iced::Color;

const PINK_PANEL: MeterSurface = MeterSurface {
    surface: Color::from_rgb8(0xFB, 0x9B, 0xA9),
    foreground: Color::from_rgb8(0x00, 0x03, 0x03),
};
const PINK_ACCENT: Color = Color::from_rgb8(0xF9, 0x47, 0x6B);
const PINK_WARNING: Color = Color::from_rgb8(0x53, 0x48, 0x00);

const DARK_PANEL: MeterSurface = MeterSurface {
    surface: Color::from_rgb8(0x1B, 0x1B, 0x1B),
    foreground: Color::from_rgb8(0xE4, 0xE4, 0xE4),
};
const DARK_ACCENT: Color = Color::from_rgb8(0x63, 0xD0, 0xDF);

fn visible_contrast(color: Color, surface: Color) -> f32 {
    contrast_ratio(opaque_over(color, surface), surface)
}

#[test]
fn usage_levels_escalate_at_eighty_and_ninety_five_percent_used() {
    assert_eq!(UsageLevel::from_used(0.0), UsageLevel::Normal);
    assert_eq!(UsageLevel::from_used(79.9), UsageLevel::Normal);
    assert_eq!(UsageLevel::from_used(80.0), UsageLevel::High);
    assert_eq!(UsageLevel::from_used(94.9), UsageLevel::High);
    assert_eq!(UsageLevel::from_used(95.0), UsageLevel::Critical);
    assert_eq!(UsageLevel::from_used(100.0), UsageLevel::Critical);
}

#[test]
fn contrast_ratio_matches_wcag_extremes() {
    assert!((contrast_ratio(Color::BLACK, Color::WHITE) - 21.0).abs() < 0.01);
    assert!((contrast_ratio(Color::WHITE, Color::WHITE) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn accent_that_blends_into_the_panel_falls_back_to_foreground() {
    assert!(visible_contrast(PINK_ACCENT, PINK_PANEL.surface) < 3.0);

    let colors = meter_colors(PINK_ACCENT, PINK_PANEL, false);

    assert_eq!(colors.fill, PINK_PANEL.foreground);
    assert_eq!(colors.marker(true), PINK_PANEL.surface);
    assert_eq!(colors.marker(false), PINK_PANEL.foreground);
    assert!(visible_contrast(colors.fill, PINK_PANEL.surface) >= 3.0);
    assert!(visible_contrast(colors.outline, PINK_PANEL.surface) >= 3.0);
}

#[test]
fn marker_contrasts_with_the_fill_inside_and_the_surface_beyond_it() {
    let colors = meter_colors(DARK_ACCENT, DARK_PANEL, false);

    assert_eq!(colors.fill, DARK_ACCENT);
    assert_eq!(colors.marker(true), DARK_PANEL.surface);
    assert_eq!(colors.marker(false), DARK_PANEL.foreground);
    assert!(visible_contrast(colors.marker(false), DARK_PANEL.surface) >= 3.0);
}

#[test]
fn legible_warning_color_is_used_for_high_usage() {
    assert_eq!(
        meter_colors(PINK_WARNING, PINK_PANEL, false).fill,
        PINK_WARNING
    );
    assert_eq!(
        meter_colors(PINK_WARNING, DARK_PANEL, false).fill,
        DARK_PANEL.foreground
    );
}

#[test]
fn high_contrast_themes_always_fill_with_foreground() {
    assert_eq!(
        meter_colors(DARK_ACCENT, DARK_PANEL, true).fill,
        DARK_PANEL.foreground
    );
}

#[test]
fn outline_uses_the_faintest_alpha_that_stays_legible() {
    let dark = meter_outline(DARK_PANEL.foreground, DARK_PANEL.surface);
    let pink = meter_outline(PINK_PANEL.foreground, PINK_PANEL.surface);

    assert!((dark.a - 0.5).abs() < f32::EPSILON);
    assert!((pink.a - 0.5).abs() < f32::EPSILON);
    assert!(visible_contrast(pink, PINK_PANEL.surface) >= 3.0);

    let washed_out = Color::from_rgb8(0x90, 0x90, 0x90);
    let grey_surface = Color::from_rgb8(0x70, 0x70, 0x70);
    assert_eq!(meter_outline(washed_out, grey_surface), washed_out);
}
