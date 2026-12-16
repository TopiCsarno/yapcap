// SPDX-License-Identifier: MPL-2.0

use crate::providers::gemini::code_assist::LoadCodeAssist;

pub const FREE_TIER: &str = "free-tier";

#[must_use]
pub fn effective_tier_id(load: &LoadCodeAssist) -> Option<String> {
    match load.paid_tier_id.as_deref() {
        Some(paid) if paid != FREE_TIER => Some(paid.to_string()),
        paid => load.tier_id.as_deref().or(paid).map(str::to_string),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(tier_id: Option<&str>, paid_tier_id: Option<&str>) -> LoadCodeAssist {
        LoadCodeAssist {
            tier_id: tier_id.map(str::to_string),
            paid_tier_id: paid_tier_id.map(str::to_string),
            cloudaicompanion_project: None,
        }
    }

    #[test]
    fn prefers_paid_tier_when_not_free() {
        let pro = load(Some(FREE_TIER), Some("g1-pro-tier"));
        assert_eq!(effective_tier_id(&pro).as_deref(), Some("g1-pro-tier"));
    }

    #[test]
    fn falls_back_to_current_tier_when_paid_is_free() {
        let standard = load(Some("standard-tier"), Some(FREE_TIER));
        assert_eq!(
            effective_tier_id(&standard).as_deref(),
            Some("standard-tier")
        );
    }

    #[test]
    fn keeps_free_paid_tier_when_current_is_missing() {
        let only_free = load(None, Some(FREE_TIER));
        assert_eq!(effective_tier_id(&only_free).as_deref(), Some(FREE_TIER));
    }

    #[test]
    fn uses_current_tier_when_paid_is_missing() {
        let current_only = load(Some("standard-tier"), None);
        assert_eq!(
            effective_tier_id(&current_only).as_deref(),
            Some("standard-tier")
        );
    }
}
