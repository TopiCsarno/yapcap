// SPDX-License-Identifier: MPL-2.0

use super::support::{isolated_xdg, test_app};
use crate::app::login::{LoginFlow, VibeLoginFlow, start_login};
use crate::config::Config;
use crate::providers::vibe::login::{VibeLoginEvent, prepare_for_reauth};
use std::fs;

#[test]
fn vibe_login_prefills_from_mistral_api_key_env() {
    let (mut env, _root) = isolated_xdg("vibe-env-prefill");
    let mut app = test_app();
    env.set("MISTRAL_API_KEY", "fake-mistral-key");

    let _ = start_login::<VibeLoginFlow>(&mut app);

    let login = app.vibe_login.as_ref().unwrap();
    assert_eq!(login.api_key, "fake-mistral-key");
    assert!(login.api_key_from_opencode);
}

#[test]
fn vibe_login_prefills_from_vibe_home_dotenv_and_prefers_process_env() {
    let (mut env, root) = isolated_xdg("vibe-dotenv-prefill");
    let vibe_home = root.join("vibe-home");
    fs::create_dir_all(&vibe_home).unwrap();
    fs::write(
        vibe_home.join(".env"),
        "MISTRAL_API_KEY=\"dotenv-mistral-key\"\n",
    )
    .unwrap();

    let mut app = test_app();
    let _ = start_login::<VibeLoginFlow>(&mut app);
    assert_eq!(
        app.vibe_login.as_ref().unwrap().api_key,
        "dotenv-mistral-key"
    );

    env.set("MISTRAL_API_KEY", "process-mistral-key");
    let mut app_with_env = test_app();
    let _ = start_login::<VibeLoginFlow>(&mut app_with_env);
    assert_eq!(
        app_with_env.vibe_login.as_ref().unwrap().api_key,
        "process-mistral-key"
    );
}

#[test]
fn vibe_login_save_always_records_stored_source() {
    let (mut env, _root) = isolated_xdg("vibe-stored-source");
    env.set("MISTRAL_API_KEY", "env-mistral-key");
    let mut app = test_app();
    let _ = start_login::<VibeLoginFlow>(&mut app);

    let _ = VibeLoginFlow::on_event(
        &mut app,
        VibeLoginEvent::LabelChanged("Personal".to_string()),
    );
    let _ = VibeLoginFlow::on_event(
        &mut app,
        VibeLoginEvent::ApiKeyChanged("typed-mistral-key".to_string()),
    );
    let _ = VibeLoginFlow::on_event(&mut app, VibeLoginEvent::Saved);

    assert_eq!(app.config.vibe_managed_accounts.len(), 1);
    assert_eq!(app.config.vibe_managed_accounts[0].api_key_source, "stored");
}

#[test]
fn vibe_reauth_reports_a_vibe_specific_missing_account_error() {
    let (_env, _root) = isolated_xdg("vibe-missing-account");

    assert_eq!(
        prepare_for_reauth(Config::default(), "missing").unwrap_err(),
        "Mistral Vibe account not found"
    );
}
