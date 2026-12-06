// SPDX-License-Identifier: MPL-2.0

use crate::account_storage::ProviderAccountStorage;
use chrono::{DateTime, Utc};
use std::path::Path;
use std::time::Duration;

mod availability;
mod redemption;
#[cfg(test)]
mod tests;

use availability::{SeenCredits, new_notification, parse};
pub(crate) use redemption::{ResetOption, ResetOutcome, consume, prepare};

const ENDPOINT: &str = "https://chatgpt.com/backend-api/wham/rate-limit-reset-credits";
const STATE_FILE: &str = "reset-notifications.json";

pub(crate) fn latest_availability(account_id: &str) -> Option<(usize, Option<DateTime<Utc>>)> {
    let storage = ProviderAccountStorage::new(crate::config::paths().codex_accounts_dir);
    let state: SeenCredits = storage
        .read_optional_json_file(account_id, STATE_FILE)
        .ok()??;
    state
        .initialized
        .then_some((state.available_count, state.earliest_expiry))
}

pub(super) async fn check_and_notify(
    account_id: &str,
    account_dir: &Path,
) -> Result<(), &'static str> {
    let root = account_dir.parent().ok_or("missing account root")?;
    let storage = ProviderAccountStorage::new(root);
    let tokens = storage
        .load_tokens(account_id)
        .map_err(|_| "no Codex credentials")?;
    let metadata = storage
        .load_metadata(account_id)
        .map_err(|_| "no Codex metadata")?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "unable to create HTTP client")?;
    let mut request = client
        .get(ENDPOINT)
        .bearer_auth(&tokens.access_token)
        .header(reqwest::header::ACCEPT, "application/json");
    if let Some(provider_account_id) = metadata.provider_account_id.as_deref() {
        request = request.header("ChatGPT-Account-Id", provider_account_id);
    }
    let response = request.send().await.map_err(|_| "reset request failed")?;
    if !response.status().is_success() {
        return Err("reset endpoint unavailable");
    }
    let body = response
        .text()
        .await
        .map_err(|_| "unable to read reset response")?;
    let available = parse(&body, Utc::now()).ok_or("invalid reset response")?;
    tracing::info!(
        available_count = available.count,
        "Codex banked resets checked"
    );
    let previous: SeenCredits = storage
        .read_optional_json_file(account_id, STATE_FILE)
        .map_err(|_| "unable to read reset state")?
        .unwrap_or_default();
    let (next, count, expiry) = new_notification(&previous, &available);
    if count == 0 {
        if next != previous {
            storage
                .write_json_file(account_id, STATE_FILE, &next)
                .map_err(|_| "unable to save reset state")?;
        }
        return Ok(());
    }
    let mut message = crate::fl!(
        "codex-reset-alert-body",
        count = count,
        account = metadata.email.as_str()
    );
    if let Some(expiry) = expiry {
        message.push(' ');
        let date = expiry.format("%Y-%m-%d %H:%M UTC").to_string();
        message.push_str(&crate::fl!(
            "codex-reset-alert-expiry",
            date = date.as_str()
        ));
    }
    let status = tokio::process::Command::new("notify-send")
        .args([
            "--app-name=YapCap",
            "--urgency=critical",
            "--expire-time=0",
            &crate::fl!("codex-reset-alert-title"),
            &message,
        ])
        .status()
        .await
        .map_err(|_| "desktop notifications unavailable")?;
    if !status.success() {
        return Err("desktop notification failed");
    }
    storage
        .write_json_file(account_id, STATE_FILE, &next)
        .map_err(|_| "unable to save reset state")
}
