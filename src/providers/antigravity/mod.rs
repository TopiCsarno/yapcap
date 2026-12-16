// SPDX-License-Identifier: MPL-2.0

mod account;
mod login;
pub mod plan_label;
pub mod quota;
mod tier;

use crate::account_storage::{ProviderAccountStorage, ProviderAccountTokens};
use crate::error::{AntigravityError, GeminiError, Result};
use crate::model::{ProviderId, ProviderIdentity, UsageHeadline, UsageSnapshot, UsageWindow};
use crate::providers::gemini::code_assist;
use crate::providers::google_oauth::{self, GoogleOAuthConfig, GoogleRefreshError};
use chrono::Utc;
use std::borrow::Cow;
use std::path::PathBuf;
use tracing::warn;

pub use account::{apply_login_account, sync_managed_accounts};
#[cfg(test)]
pub use login::AntigravityLoginSuccess;
pub use login::{
    AntigravityLoginEvent, AntigravityLoginState, AntigravityLoginStatus, prepare,
    prepare_for_reauth,
};

pub const DEFAULT_HOST: &str = "cloudcode-pa.googleapis.com";
pub const DEFAULT_CLIENT_ID: &str =
    "1071006060591-tmhssin2h21lcre235vtolojh4g403ep.apps.googleusercontent.com";
pub const DEFAULT_CLIENT_SECRET: &str = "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";

pub const SCOPE: &str = "openid https://www.googleapis.com/auth/userinfo.email https://www.googleapis.com/auth/userinfo.profile https://www.googleapis.com/auth/cloud-platform https://www.googleapis.com/auth/aicode";

pub const IDE_TYPE: &str = "ANTIGRAVITY";
pub const DEFAULT_USER_AGENT: &str = "antigravity/cli/1.5.29";

const HOST_ENV: &str = "YAPCAP_ANTIGRAVITY_HOST";
const CLIENT_ID_ENV: &str = "YAPCAP_ANTIGRAVITY_CLIENT_ID";
const CLIENT_SECRET_ENV: &str = "YAPCAP_ANTIGRAVITY_CLIENT_SECRET";
const USER_AGENT_ENV: &str = "YAPCAP_ANTIGRAVITY_USER_AGENT";

fn env_override(key: &str, default: &'static str) -> Cow<'static, str> {
    match std::env::var(key) {
        Ok(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                Cow::Borrowed(default)
            } else {
                Cow::Owned(trimmed.to_string())
            }
        }
        Err(_) => Cow::Borrowed(default),
    }
}

#[must_use]
pub fn host() -> Cow<'static, str> {
    env_override(HOST_ENV, DEFAULT_HOST)
}

#[must_use]
pub fn user_agent() -> Cow<'static, str> {
    let candidate = env_override(USER_AGENT_ENV, DEFAULT_USER_AGENT);
    if reqwest::header::HeaderValue::from_str(candidate.as_ref()).is_ok() {
        candidate
    } else {
        warn!(
            env = USER_AGENT_ENV,
            "ignoring invalid Antigravity User-Agent override"
        );
        Cow::Borrowed(DEFAULT_USER_AGENT)
    }
}

#[must_use]
pub fn oauth_config() -> GoogleOAuthConfig {
    GoogleOAuthConfig {
        client_id: env_override(CLIENT_ID_ENV, DEFAULT_CLIENT_ID),
        client_secret: env_override(CLIENT_SECRET_ENV, DEFAULT_CLIENT_SECRET),
        scope: Cow::Borrowed(SCOPE),
    }
}

#[must_use]
pub fn load_code_assist_url() -> String {
    format!("https://{}/v1internal:loadCodeAssist", host())
}

#[must_use]
pub fn retrieve_user_quota_summary_url() -> String {
    format!("https://{}/v1internal:retrieveUserQuotaSummary", host())
}

struct FetchEndpoints {
    load_code_assist: String,
    retrieve_user_quota: String,
    token: String,
    user_agent: String,
}

impl Default for FetchEndpoints {
    fn default() -> Self {
        Self {
            load_code_assist: load_code_assist_url(),
            retrieve_user_quota: retrieve_user_quota_summary_url(),
            token: google_oauth::TOKEN_ENDPOINT.to_string(),
            user_agent: user_agent().into_owned(),
        }
    }
}

pub async fn fetch(
    client: &reqwest::Client,
    account_id: &str,
    account_dir: PathBuf,
) -> Result<UsageSnapshot, AntigravityError> {
    fetch_at(client, account_id, account_dir, FetchEndpoints::default()).await
}

async fn fetch_at(
    client: &reqwest::Client,
    account_id: &str,
    account_dir: PathBuf,
    endpoints: FetchEndpoints,
) -> Result<UsageSnapshot, AntigravityError> {
    let root = account_dir
        .parent()
        .ok_or_else(|| AntigravityError::AccountStorage("invalid account dir path".to_string()))?;
    let storage = ProviderAccountStorage::new(root);

    let now = Utc::now();
    let mut tokens = storage
        .load_tokens(account_id)
        .map_err(|e| AntigravityError::AccountStorage(e.to_string()))?;

    if google_oauth::needs_refresh(tokens.expires_at, now) {
        tokens = reactive_refresh(client, &endpoints.token, &storage, account_id, &tokens).await?;
    }

    let mut refreshed_once = false;
    let load = match load_code_assist(
        client,
        &endpoints.load_code_assist,
        &tokens.access_token,
        &endpoints.user_agent,
    )
    .await
    {
        Ok(load) => load,
        Err(AntigravityError::Unauthorized) => {
            tokens =
                reactive_refresh(client, &endpoints.token, &storage, account_id, &tokens).await?;
            refreshed_once = true;
            load_code_assist(
                client,
                &endpoints.load_code_assist,
                &tokens.access_token,
                &endpoints.user_agent,
            )
            .await?
        }
        Err(other) => return Err(other),
    };
    let effective_tier = tier::effective_tier_id(&load);
    let tier_id = effective_tier.as_deref().unwrap_or_default();
    let project = load.cloudaicompanion_project.clone();

    let summary = match quota::retrieve_user_quota_summary_typed(
        client,
        &endpoints.retrieve_user_quota,
        &tokens.access_token,
        project.as_deref(),
        &endpoints.user_agent,
    )
    .await
    {
        Ok(summary) => summary,
        Err(AntigravityError::Unauthorized) if !refreshed_once => {
            tokens =
                reactive_refresh(client, &endpoints.token, &storage, account_id, &tokens).await?;
            quota::retrieve_user_quota_summary_typed(
                client,
                &endpoints.retrieve_user_quota,
                &tokens.access_token,
                project.as_deref(),
                &endpoints.user_agent,
            )
            .await?
        }
        Err(other) => return Err(other),
    };

    let windows = quota::normalize_quota_summary(&summary);
    if windows.is_empty() {
        return Err(AntigravityError::NoUsageData);
    }
    let headline = headline_index(&windows);

    let now = Utc::now();
    let metadata = storage
        .load_metadata(account_id)
        .map_err(|e| AntigravityError::AccountStorage(e.to_string()))?;
    let email = Some(metadata.email.clone()).filter(|email| !email.is_empty());
    let plan = plan_label::plan_label(tier_id).to_string();

    let mut updated_metadata = metadata.clone();
    updated_metadata.antigravity_last_tier_id = effective_tier;
    updated_metadata.updated_at = now;
    if let Err(error) = storage.save_metadata(account_id, &updated_metadata) {
        warn!(account_id, error = %error, "antigravity metadata save failed");
    }

    let snapshot = UsageSnapshot {
        provider: ProviderId::Antigravity,
        source: "OAuth".to_string(),
        updated_at: now,
        headline: UsageHeadline(headline),
        windows,
        provider_cost: None,
        extra_usage: None,
        identity: ProviderIdentity {
            email,
            plan: Some(plan),
            ..Default::default()
        },
    };
    let _ = storage.save_snapshot(account_id, &snapshot);
    Ok(snapshot)
}

fn headline_index(windows: &[UsageWindow]) -> usize {
    let position = |seconds: i64| {
        windows
            .iter()
            .position(|window| window.window_seconds == Some(seconds))
    };
    position(quota::FIVE_HOUR_WINDOW_SECONDS)
        .or_else(|| position(quota::WEEKLY_WINDOW_SECONDS))
        .unwrap_or(0)
}

async fn load_code_assist(
    client: &reqwest::Client,
    endpoint: &str,
    access_token: &str,
    user_agent: &str,
) -> Result<code_assist::LoadCodeAssist, AntigravityError> {
    code_assist::load_code_assist_typed(client, endpoint, IDE_TYPE, access_token, Some(user_agent))
        .await
        .map_err(map_load_error)
}

fn map_load_error(error: GeminiError) -> AntigravityError {
    match error {
        GeminiError::Unauthorized => AntigravityError::Unauthorized,
        GeminiError::RateLimited { retry_after_secs } => {
            AntigravityError::RateLimited { retry_after_secs }
        }
        GeminiError::LoadCodeAssistRequest(source) => {
            AntigravityError::LoadCodeAssistRequest(source)
        }
        GeminiError::LoadCodeAssistHttp { status } => {
            AntigravityError::LoadCodeAssistHttp { status }
        }
        GeminiError::LoadCodeAssistParse(detail) => AntigravityError::LoadCodeAssistParse(detail),
        other => AntigravityError::LoadCodeAssistParse(other.to_string()),
    }
}

async fn reactive_refresh(
    client: &reqwest::Client,
    token_endpoint: &str,
    storage: &ProviderAccountStorage,
    account_id: &str,
    previous: &ProviderAccountTokens,
) -> Result<ProviderAccountTokens, AntigravityError> {
    let refreshed = google_oauth::refresh_access_token_at(
        &oauth_config(),
        client,
        token_endpoint,
        &previous.refresh_token,
        Utc::now(),
    )
    .await
    .map_err(map_refresh_error)?;
    let new_tokens = ProviderAccountTokens {
        access_token: refreshed.access_token,
        refresh_token: refreshed.refresh_token,
        expires_at: refreshed.expires_at,
        scope: refreshed.scope,
        token_id: None,
    };
    let _ = storage.save_tokens(account_id, &new_tokens);
    Ok(new_tokens)
}

fn map_refresh_error(error: GoogleRefreshError) -> AntigravityError {
    match error {
        GoogleRefreshError::Request(source) => AntigravityError::TokenRefreshRequest(source),
        GoogleRefreshError::RateLimited { retry_after_secs } => {
            AntigravityError::RateLimited { retry_after_secs }
        }
        GoogleRefreshError::Http { status } => AntigravityError::TokenRefreshHttp { status },
        GoogleRefreshError::Decode(source) => AntigravityError::TokenRefreshDecode(source),
        GoogleRefreshError::Parse(detail) => AntigravityError::TokenRefreshParse(detail),
    }
}

#[cfg(test)]
mod tests;
