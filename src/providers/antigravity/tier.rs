// SPDX-License-Identifier: MPL-2.0

use crate::providers::gemini::code_assist::LoadCodeAssist;

const FREE_TIER: &str = "free-tier";

#[must_use]
pub fn effective_tier_id(load: &LoadCodeAssist) -> Option<String> {
    let current = load
        .tier_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty());
    let paid = load.paid_tier_id.as_deref();
    paid.filter(|id| *id != FREE_TIER)
        .or(current)
        .or(paid)
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::gemini::code_assist::parse_load_code_assist;

    fn resolve(raw: &str) -> Option<String> {
        effective_tier_id(&parse_load_code_assist(raw).unwrap())
    }

    #[test]
    fn paid_non_free_beats_current() {
        let raw = r#"{"currentTier":{"id":"free-tier"},"paidTier":{"id":"g1-pro-tier"}}"#;
        assert_eq!(resolve(raw).as_deref(), Some("g1-pro-tier"));
    }

    #[test]
    fn ultra_paid_beats_free_current() {
        let raw = r#"{"currentTier":{"id":"free-tier"},"paidTier":{"id":"g1-ultra-tier"}}"#;
        assert_eq!(resolve(raw).as_deref(), Some("g1-ultra-tier"));
    }

    #[test]
    fn paid_free_defers_to_current_standard() {
        let raw = r#"{"currentTier":{"id":"standard-tier"},"paidTier":{"id":"free-tier"}}"#;
        assert_eq!(resolve(raw).as_deref(), Some("standard-tier"));
    }

    #[test]
    fn paid_free_with_current_free_is_free() {
        let raw = r#"{"currentTier":{"id":"free-tier"},"paidTier":{"id":"free-tier"}}"#;
        assert_eq!(resolve(raw).as_deref(), Some("free-tier"));
    }

    #[test]
    fn only_paid_tier_is_used() {
        assert_eq!(
            resolve(r#"{"paidTier":{"id":"g1-pro-tier"}}"#).as_deref(),
            Some("g1-pro-tier")
        );
        assert_eq!(
            resolve(r#"{"paidTier":{"id":"free-tier"}}"#).as_deref(),
            Some("free-tier")
        );
    }

    #[test]
    fn null_or_blank_paid_falls_back_to_current() {
        let current = r#""currentTier":{"id":"standard-tier"}"#;
        for paid in [
            r#""paidTier":null"#,
            r#""paidTier":{}"#,
            r#""paidTier":{"id":""}"#,
        ] {
            let raw = format!("{{{current},{paid}}}");
            assert_eq!(resolve(&raw).as_deref(), Some("standard-tier"), "{paid}");
        }
    }

    #[test]
    fn padded_ids_are_trimmed_before_comparison() {
        let raw = r#"{"currentTier":{"id":" standard-tier"},"paidTier":{"id":"free-tier "}}"#;
        assert_eq!(resolve(raw).as_deref(), Some("standard-tier"));
        let raw = r#"{"currentTier":{"id":"free-tier"},"paidTier":{"id":" g1-pro-tier "}}"#;
        assert_eq!(resolve(raw).as_deref(), Some("g1-pro-tier"));
    }

    #[test]
    fn blank_current_and_missing_paid_is_none() {
        assert_eq!(resolve(r#"{"currentTier":{"id":" "}}"#), None);
        assert_eq!(resolve("{}"), None);
    }
}
