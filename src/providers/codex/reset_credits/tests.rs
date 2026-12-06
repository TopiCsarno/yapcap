// SPDX-License-Identifier: MPL-2.0

use super::availability::{SeenCredits, new_notification, parse};
use super::*;
use crate::account_storage::ProviderAccountStorage;
use chrono::Utc;

fn baseline() -> SeenCredits {
    SeenCredits {
        initialized: true,
        ..SeenCredits::default()
    }
}

#[test]
fn first_observation_is_a_silent_baseline() {
    let body = r#"{"available_count":3,"credits":[{"id":"a","status":"available"},{"id":"b","status":"available"}]}"#;
    let available = parse(body, Utc::now()).unwrap();
    let (seen, count, expiry) = new_notification(&SeenCredits::default(), &available);
    assert_eq!(count, 0);
    assert_eq!(expiry, None);
    assert!(seen.initialized);
    assert_eq!(seen.available_count, 3);
    assert_eq!(new_notification(&seen, &available).1, 0);
    let more = parse(
        r#"{"available_count":4,"credits":[{"id":"a","status":"available"},{"id":"b","status":"available"},{"id":"c","status":"available"}]}"#,
        Utc::now(),
    )
    .unwrap();
    assert_eq!(new_notification(&seen, &more).1, 1);
}

#[test]
fn notifies_new_available_reset_only_once_per_credit() {
    let now = Utc::now();
    let body = r#"{"available_count":1,"credits":[{"id":"secret-a","status":"available","granted_at":"2026-09-01T00:00:00Z","expires_at":"2027-09-01T00:00:00Z"},{"id":"secret-b","status":"redeemed"}]}"#;
    let availability = parse(body, now).unwrap();
    let (seen, count, expiry) = new_notification(&baseline(), &availability);
    assert_eq!(count, 1);
    assert!(expiry.is_some());
    assert!(!serde_json::to_string(&seen).unwrap().contains("secret-a"));
    assert_eq!(new_notification(&seen, &availability).1, 0);
}

#[test]
fn distinguishes_new_credit_when_total_count_is_unchanged() {
    let now = Utc::now();
    let first = parse(r#"{"credits":[{"id":"first","status":"available"}]}"#, now).unwrap();
    let (seen, _, _) = new_notification(&baseline(), &first);
    let second = parse(r#"{"credits":[{"id":"second","status":"available"}]}"#, now).unwrap();
    assert_eq!(new_notification(&seen, &second).1, 1);
}

#[test]
fn rejects_invalid_responses_and_expired_credits() {
    assert!(parse("{}", Utc::now()).is_none());
    let expired = parse(r#"{"available_count":0,"credits":[{"id":"old","status":"available","expires_at":"2020-01-01T00:00:00Z"}]}"#, Utc::now()).unwrap();
    assert_eq!(new_notification(&baseline(), &expired).1, 0);
}

#[test]
fn count_only_response_rearms_after_balance_returns_to_zero() {
    let now = Utc::now();
    let one = parse(r#"{"available_count":1}"#, now).unwrap();
    let none = parse(r#"{"available_count":0}"#, now).unwrap();
    let (seen, count, _) = new_notification(&baseline(), &one);
    assert_eq!(count, 1);
    let (empty, count, _) = new_notification(&seen, &none);
    assert_eq!(count, 0);
    assert_eq!(empty.unidentified_count, 0);
    assert_eq!(new_notification(&empty, &one).1, 1);
}

#[test]
fn nested_response_and_repeated_credit_are_not_reported_twice() {
    let body = r#"{"rate_limit_reset_credits":{"available_count":1,"credits":[{"id":"same","status":"available"},{"id":"same","status":"available"}]}}"#;
    let available = parse(body, Utc::now()).unwrap();
    let (seen, count, _) = new_notification(&baseline(), &available);
    assert_eq!(count, 1);
    let temp = tempfile::tempdir().unwrap();
    let storage = ProviderAccountStorage::new(temp.path());
    storage
        .write_json_file("codex-test", STATE_FILE, &seen)
        .unwrap();
    let restored: SeenCredits = storage.read_json_file("codex-test", STATE_FILE).unwrap();
    assert_eq!(new_notification(&restored, &available).1, 0);
}

#[test]
fn available_count_and_expiry_are_kept_for_the_popup() {
    let now = Utc::now();
    let available = parse(
        r#"{"credits":[{"id":"first","status":"available","expires_at":"2027-09-01T00:00:00Z"}]}"#,
        now,
    )
    .unwrap();
    let (first, _, _) = new_notification(&baseline(), &available);
    assert_eq!(first.available_count, 1);
    assert!(first.earliest_expiry.is_some());
    let empty = parse(r#"{"available_count":0,"credits":[]}"#, now).unwrap();
    let (cleared, count, _) = new_notification(&first, &empty);
    assert_eq!(count, 0);
    assert_eq!(cleared.available_count, 0);
    assert_eq!(cleared.earliest_expiry, None);
    assert!(cleared.initialized);
}
