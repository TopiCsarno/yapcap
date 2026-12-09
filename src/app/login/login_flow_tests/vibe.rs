use super::support::{isolated_xdg, test_app};
use crate::app::login::{VibeLoginFlow, start_login};
use crate::config::Config;
use crate::providers::vibe::login::prepare_for_reauth;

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
fn vibe_reauth_reports_a_vibe_specific_missing_account_error() {
    let (_env, _root) = isolated_xdg("vibe-missing-account");

    assert_eq!(
        prepare_for_reauth(Config::default(), "missing").unwrap_err(),
        "Mistral Vibe account not found"
    );
}
