use super::*;
use crate::model::{ProviderIdentity, UsageHeadline};
use crate::providers::antigravity::quota::{
    WEEKLY_WINDOW_SECONDS, normalize_quota_summary, parse_quota_summary,
};

const FIVE_HOUR: Option<i64> = Some(FIVE_HOUR_WINDOW_SECONDS);
const WEEKLY: Option<i64> = Some(WEEKLY_WINDOW_SECONDS);
const GEMINI: &str = "Gemini Models";
const THIRD_PARTY: &str = "Claude and GPT models";

fn window(label: &str, window_seconds: Option<i64>, group: Option<&str>) -> UsageWindow {
    UsageWindow {
        label: label.to_string(),
        used_percent: 10.0,
        reset_at: None,
        window_seconds,
        reset_description: None,
        group: group.map(str::to_string),
    }
}

fn grouped(label: &str, group: &str, window_seconds: Option<i64>, used: f32) -> UsageWindow {
    UsageWindow {
        used_percent: used,
        ..window(label, window_seconds, Some(group))
    }
}

fn snapshot(provider: ProviderId, windows: Vec<UsageWindow>) -> UsageSnapshot {
    UsageSnapshot {
        provider,
        source: "test".to_string(),
        updated_at: Utc::now(),
        headline: UsageHeadline(0),
        windows,
        provider_cost: None,
        extra_usage: None,
        identity: ProviderIdentity::default(),
    }
}

fn labels(windows: Option<AppletWindows<'_>>) -> (String, Option<String>) {
    let windows = windows.expect("applet windows");
    (
        windows.primary.label.clone(),
        windows.secondary.map(|window| window.label.clone()),
    )
}

fn expected(primary: &str, secondary: Option<&str>) -> (String, Option<String>) {
    (primary.to_string(), secondary.map(str::to_string))
}

fn four_group_windows(gemini: [f32; 2], third_party: [f32; 2]) -> Vec<UsageWindow> {
    vec![
        grouped("Gemini Weekly", GEMINI, WEEKLY, gemini[1]),
        grouped("Gemini 5h", GEMINI, FIVE_HOUR, gemini[0]),
        grouped("3p Weekly", THIRD_PARTY, WEEKLY, third_party[1]),
        grouped("3p 5h", THIRD_PARTY, FIVE_HOUR, third_party[0]),
    ]
}

#[test]
fn applet_windows_returns_first_two() {
    let snap = snapshot(
        ProviderId::Codex,
        vec![
            window("first", None, None),
            window("second", None, None),
            window("third", None, None),
        ],
    );
    assert_eq!(
        labels(snap.applet_windows(None, Utc::now())),
        expected("first", Some("second"))
    );
}

#[test]
fn applet_windows_preserves_single_window_shape() {
    let snap = snapshot(
        ProviderId::Copilot,
        vec![window("premium_interactions", None, None)],
    );
    assert_eq!(
        labels(snap.applet_windows(None, Utc::now())),
        expected("premium_interactions", None)
    );
}

#[test]
fn cursor_applet_windows_use_total_and_api() {
    let snap = snapshot(
        ProviderId::Cursor,
        vec![
            window("Total", None, None),
            window("Auto + Composer", None, None),
            window("API", None, None),
        ],
    );
    assert_eq!(
        labels(snap.applet_windows(None, Utc::now())),
        expected("Total", Some("API"))
    );
}

#[test]
fn antigravity_applet_falls_back_to_first_two_when_ungrouped() {
    let snap = snapshot(
        ProviderId::Antigravity,
        vec![
            window("Weekly", WEEKLY, None),
            window("5h", FIVE_HOUR, None),
        ],
    );
    assert_eq!(
        labels(snap.applet_windows(None, Utc::now())),
        expected("Weekly", Some("5h"))
    );
}

#[test]
fn antigravity_applet_falls_back_when_no_five_hour_windows() {
    let snap = snapshot(
        ProviderId::Antigravity,
        vec![window("A", WEEKLY, None), window("B", WEEKLY, None)],
    );
    assert_eq!(
        labels(snap.applet_windows(None, Utc::now())),
        expected("A", Some("B"))
    );
}

#[test]
fn auto_selects_busiest_group_with_five_hour_then_weekly() {
    let snap = snapshot(
        ProviderId::Antigravity,
        four_group_windows([15.0, 10.0], [25.0, 40.0]),
    );
    assert_eq!(
        labels(snap.applet_windows(None, Utc::now())),
        expected("3p 5h", Some("3p Weekly"))
    );
}

#[test]
fn auto_breaks_ties_by_api_order() {
    let snap = snapshot(
        ProviderId::Antigravity,
        four_group_windows([0.0, 0.0], [0.0, 0.0]),
    );
    assert_eq!(
        labels(snap.applet_windows(None, Utc::now())),
        expected("Gemini 5h", Some("Gemini Weekly"))
    );
}

#[test]
fn auto_ranks_groups_by_displayed_percent_after_reset() {
    let now = Utc::now();
    let mut windows = four_group_windows([90.0, 5.0], [40.0, 20.0]);
    windows[1].reset_at = Some(now - chrono::Duration::minutes(5));
    let snap = snapshot(ProviderId::Antigravity, windows);
    assert_eq!(
        snap.quota_group_selection(None, now).map(|s| s.selected),
        Some(THIRD_PARTY)
    );
    assert_eq!(
        labels(snap.applet_windows(None, now)),
        expected("3p 5h", Some("3p Weekly"))
    );
}

#[test]
fn pinned_group_overrides_busier_group_and_falls_back_when_stale() {
    let snap = snapshot(
        ProviderId::Antigravity,
        four_group_windows([2.0, 5.0], [80.0, 60.0]),
    );
    assert_eq!(
        labels(snap.applet_windows(Some(GEMINI), Utc::now())),
        expected("Gemini 5h", Some("Gemini Weekly"))
    );
    assert_eq!(
        labels(snap.applet_windows(Some("Removed Group"), Utc::now())),
        expected("3p 5h", Some("3p Weekly"))
    );
}

#[test]
fn free_tier_fixture_keeps_both_weekly_bars() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/antigravity/retrieve_user_quota_free_response.json");
    let raw = std::fs::read_to_string(path).expect("fixture exists");
    let captured: serde_json::Value = serde_json::from_str(&raw).expect("valid json");
    let body = captured["body_text"].as_str().expect("body_text");
    let response = parse_quota_summary(body).expect("parses");
    let snap = snapshot(ProviderId::Antigravity, normalize_quota_summary(&response));
    let now = snap.windows[0].reset_at.expect("reset_at") - chrono::Duration::days(1);

    let windows = snap.applet_windows(None, now).expect("applet windows");
    assert_eq!(windows.primary.group.as_deref(), Some(THIRD_PARTY));
    assert_eq!(
        windows.secondary.and_then(|window| window.group.as_deref()),
        Some(GEMINI)
    );
    assert!(
        [windows.primary, windows.secondary.unwrap()]
            .iter()
            .all(|window| window.window_seconds == WEEKLY)
    );
}

#[test]
fn pinnable_groups_requires_two_groups_and_excludes_cursor() {
    let mut snap = snapshot(
        ProviderId::Antigravity,
        vec![
            grouped("5h", GEMINI, FIVE_HOUR, 10.0),
            grouped("Weekly", GEMINI, WEEKLY, 20.0),
        ],
    );
    assert_eq!(snap.quota_group_selection(None, Utc::now()), None);

    snap.windows
        .push(grouped("5h", THIRD_PARTY, FIVE_HOUR, 5.0));
    assert_eq!(
        snap.quota_group_selection(None, Utc::now())
            .map(|selection| selection.groups),
        Some(vec![GEMINI, THIRD_PARTY])
    );

    snap.provider = ProviderId::Cursor;
    assert_eq!(snap.quota_group_selection(None, Utc::now()), None);
}
