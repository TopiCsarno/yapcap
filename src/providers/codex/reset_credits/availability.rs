// SPDX-License-Identifier: MPL-2.0

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Default, Deserialize)]
pub(super) struct Credits {
    pub(super) available_count: Option<usize>,
    pub(super) credits: Option<Vec<Credit>>,
    pub(super) rate_limit_reset_credits: Option<Box<Credits>>,
}

#[derive(Deserialize)]
pub(super) struct Credit {
    pub(super) id: Option<String>,
    pub(super) status: Option<String>,
    pub(super) granted_at: Option<Value>,
    pub(super) expires_at: Option<Value>,
}

#[derive(Default, Deserialize, Serialize, PartialEq, Eq)]
pub(super) struct SeenCredits {
    pub(super) fingerprints: Vec<String>,
    pub(super) unidentified_count: usize,
    #[serde(default)]
    pub(super) available_count: usize,
    #[serde(default)]
    pub(super) earliest_expiry: Option<DateTime<Utc>>,
    #[serde(default)]
    pub(super) initialized: bool,
}

pub(super) struct AvailableCredit {
    pub(super) fingerprint: String,
    pub(super) expires_at: Option<DateTime<Utc>>,
}

pub(super) struct Availability {
    pub(super) credits: Vec<AvailableCredit>,
    pub(super) count: usize,
}

pub(super) fn timestamp(value: &Value) -> Option<DateTime<Utc>> {
    match value {
        Value::String(text) => DateTime::parse_from_rfc3339(text)
            .ok()
            .map(|date| date.with_timezone(&Utc)),
        Value::Number(number) => {
            let epoch = number.as_i64()?;
            let seconds = if epoch.unsigned_abs() > 10_000_000_000 {
                epoch / 1000
            } else {
                epoch
            };
            DateTime::from_timestamp(seconds, 0)
        }
        _ => None,
    }
}

pub(super) fn parse(body: &str, now: DateTime<Utc>) -> Option<Availability> {
    let response: Credits = serde_json::from_str(body).ok()?;
    let payload = response
        .rate_limit_reset_credits
        .as_deref()
        .unwrap_or(&response);
    if payload.available_count.is_none() && payload.credits.is_none() {
        return None;
    }
    let credits = payload
        .credits
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .filter(|credit| credit.status.as_deref() == Some("available"))
        .filter_map(|credit| {
            let expires_at = credit.expires_at.as_ref().and_then(timestamp);
            if expires_at.is_some_and(|expiry| expiry <= now) {
                return None;
            }
            let issued = credit
                .granted_at
                .as_ref()
                .map_or(String::new(), Value::to_string);
            let expires = credit
                .expires_at
                .as_ref()
                .map_or(String::new(), Value::to_string);
            let id = credit.id.as_deref().unwrap_or("");
            if id.is_empty() && issued.is_empty() && expires.is_empty() {
                return None;
            }
            let identity = format!("{id}:{issued}:{expires}");
            Some(AvailableCredit {
                fingerprint: format!("{:x}", Sha256::digest(identity.as_bytes())),
                expires_at,
            })
        })
        .collect::<Vec<_>>();
    let count = payload.available_count.unwrap_or(credits.len());
    Some(Availability { credits, count })
}

pub(super) fn new_notification(
    previous: &SeenCredits,
    available: &Availability,
) -> (SeenCredits, usize, Option<DateTime<Utc>>) {
    let mut next = SeenCredits {
        fingerprints: previous.fingerprints.clone(),
        unidentified_count: previous.unidentified_count,
        available_count: available.count,
        earliest_expiry: available
            .credits
            .iter()
            .filter_map(|credit| credit.expires_at)
            .min(),
        initialized: true,
    };
    let mut new_count = 0;
    let mut expiry: Option<DateTime<Utc>> = None;
    for credit in &available.credits {
        if !next.fingerprints.contains(&credit.fingerprint) {
            next.fingerprints.push(credit.fingerprint.clone());
            new_count += 1;
            expiry = match (expiry, credit.expires_at) {
                (Some(first), Some(second)) => Some(first.min(second)),
                (first, second) => first.or(second),
            };
        }
    }
    let unidentified = available.count.saturating_sub(available.credits.len());
    let new_unidentified = unidentified.saturating_sub(previous.unidentified_count);
    next.unidentified_count = unidentified;
    if !previous.initialized {
        return (next, 0, None);
    }
    (next, new_count + new_unidentified, expiry)
}
