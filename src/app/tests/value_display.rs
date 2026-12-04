use super::*;
use crate::app::applet::{
    APPLET_DEFAULT_FONT_SIZE, applet_value_cell_width_for_text, applet_value_text,
};
use crate::config::PanelValueDisplay;
use crate::model::{ProviderCost, ProviderIdentity, UsageHeadline, UsageSnapshot, UsageWindow};

#[test]
fn applet_value_cell_width_matches_display_mode() {
    assert_eq!(
        applet_value_cell_width_for_text("100.0%", APPLET_DEFAULT_FONT_SIZE),
        applet_percent_cell_width()
    );
    let amount_text = "x".repeat(21);
    let expected_amount = 21.0 * crate::app::APPLET_PERCENT_GLYPH_WIDTH
        + crate::app::APPLET_PERCENT_CELL_HORIZONTAL_PAD;
    assert_eq!(
        applet_value_cell_width_for_text(&amount_text, APPLET_DEFAULT_FONT_SIZE),
        expected_amount
    );
    let both_text = "x".repeat(30);
    let expected_both = 30.0 * crate::app::APPLET_PERCENT_GLYPH_WIDTH
        + crate::app::APPLET_PERCENT_CELL_HORIZONTAL_PAD;
    assert_eq!(
        applet_value_cell_width_for_text(&both_text, APPLET_DEFAULT_FONT_SIZE),
        expected_both
    );
}

#[test]
fn applet_value_cell_width_uses_actual_text_length() {
    let short = applet_value_cell_width_for_text("0.0%", APPLET_DEFAULT_FONT_SIZE);
    let worst_case = applet_value_cell_width_for_text("100.0%", APPLET_DEFAULT_FONT_SIZE);

    assert!(short < worst_case);
    assert_eq!(
        short,
        4.0 * crate::app::APPLET_PERCENT_GLYPH_WIDTH
            + crate::app::APPLET_PERCENT_CELL_HORIZONTAL_PAD
    );
}

#[test]
fn applet_value_cell_width_scales_with_font_size() {
    let text = "100.0%";
    let base = applet_value_cell_width_for_text(text, APPLET_DEFAULT_FONT_SIZE);
    let scaled = applet_value_cell_width_for_text(text, APPLET_DEFAULT_FONT_SIZE * 2.0);
    let char_scaled_base = base - crate::app::APPLET_PERCENT_CELL_HORIZONTAL_PAD;
    let char_scaled_doubled = scaled - crate::app::APPLET_PERCENT_CELL_HORIZONTAL_PAD;

    assert!((char_scaled_doubled - 2.0 * char_scaled_base).abs() < f32::EPSILON);
}

#[test]
fn applet_value_text_switches_between_percent_amount_and_both() {
    let snapshot = UsageSnapshot {
        provider: ProviderId::OpenRouter,
        source: "test".to_string(),
        updated_at: Utc::now(),
        headline: UsageHeadline(0),
        windows: vec![UsageWindow {
            label: "Credits".to_string(),
            used_percent: 25.0,
            reset_at: None,
            window_seconds: None,
            reset_description: None,
            group: None,
        }],
        provider_cost: Some(ProviderCost {
            used: 25.0,
            limit: Some(100.0),
            units: "USD".to_string(),
        }),
        extra_usage: None,
        identity: ProviderIdentity::default(),
    };
    let now = snapshot.updated_at;

    assert_eq!(
        applet_value_text(
            Some(&snapshot),
            None,
            now,
            UsageAmountFormat::Used,
            PanelValueDisplay::Percent
        ),
        "25.0%"
    );
    assert_eq!(
        applet_value_text(
            Some(&snapshot),
            None,
            now,
            UsageAmountFormat::Used,
            PanelValueDisplay::Amount
        ),
        "$ 25.00 / $ 100.00"
    );
    assert_eq!(
        applet_value_text(
            Some(&snapshot),
            None,
            now,
            UsageAmountFormat::Used,
            PanelValueDisplay::Both
        ),
        "25.0% · $ 25.00 / $ 100.00"
    );
}

#[test]
fn applet_value_text_amount_falls_back_to_percent_without_cost() {
    let snapshot = UsageSnapshot {
        provider: ProviderId::Codex,
        source: "test".to_string(),
        updated_at: Utc::now(),
        headline: UsageHeadline(0),
        windows: vec![UsageWindow {
            label: "Session".to_string(),
            used_percent: 40.0,
            reset_at: None,
            window_seconds: None,
            reset_description: None,
            group: None,
        }],
        provider_cost: None,
        extra_usage: None,
        identity: ProviderIdentity::default(),
    };
    let now = snapshot.updated_at;

    assert_eq!(
        applet_value_text(
            Some(&snapshot),
            None,
            now,
            UsageAmountFormat::Used,
            PanelValueDisplay::Amount
        ),
        "40.0%"
    );
    assert_eq!(
        applet_value_text(
            Some(&snapshot),
            None,
            now,
            UsageAmountFormat::Used,
            PanelValueDisplay::Both
        ),
        "40.0%"
    );
    assert_eq!(
        applet_value_text(
            None,
            None,
            now,
            UsageAmountFormat::Used,
            PanelValueDisplay::Both
        ),
        "0.0%"
    );
}
