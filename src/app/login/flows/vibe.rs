use super::super::{LoginEventKind, LoginFlow, apply_login_success};
use crate::account_selection::select_account_after_login;
use crate::app::{AppModel, Config, Handle, Message, ProviderId, Task, vibe};
use crate::providers::vibe::login::{VibeLoginEvent, VibeLoginState, VibeLoginStatus};

pub(crate) struct VibeLoginFlow;

impl LoginFlow for VibeLoginFlow {
    type State = VibeLoginState;
    type Event = VibeLoginEvent;
    const PROVIDER: ProviderId = ProviderId::Vibe;

    fn state(app: &AppModel) -> &Option<Self::State> {
        &app.vibe_login
    }
    fn state_mut(app: &mut AppModel) -> &mut Option<Self::State> {
        &mut app.vibe_login
    }
    fn handle_mut(app: &mut AppModel) -> &mut Option<Handle> {
        &mut app.vibe_login_handle
    }
    fn is_running(state: &Self::State) -> bool {
        state.status == VibeLoginStatus::Editing
    }
    fn log_id(state: &Self::State) -> &str {
        &state.account_id
    }
    fn status_debug(state: &Self::State) -> String {
        format!("{:?}", state.status)
    }
    fn account_exists(config: &Config, account_id: &str) -> bool {
        config
            .vibe_managed_accounts
            .iter()
            .any(|a| a.id == account_id)
    }
    fn failed_state(error: String) -> Self::State {
        let mut state = VibeLoginState::new("failed".to_string());
        state.status = VibeLoginStatus::Failed;
        state.error = Some(error);
        state
    }
    fn prepare(config: Config) -> Result<(Self::State, cosmic::iced::Task<Self::Event>), String> {
        let _ = config;
        Ok((vibe::login::prepare(), cosmic::iced::Task::none()))
    }
    fn prepare_for_reauth(
        config: Config,
        account_id: &str,
    ) -> Result<(Self::State, cosmic::iced::Task<Self::Event>), String> {
        vibe::login::prepare_for_reauth(config, account_id)
            .map(|state| (state, cosmic::iced::Task::none()))
    }
    fn wrap_event(event: Self::Event) -> Message {
        Message::LoginEvent(ProviderId::Vibe, Box::new(LoginEventKind::Vibe(event)))
    }
    fn on_event(app: &mut AppModel, event: Self::Event) -> Task<Message> {
        match event {
            VibeLoginEvent::ApiKeyChanged(api_key) => {
                if let Some(login) = app.vibe_login.as_mut() {
                    login.update_api_key(api_key);
                }
                Task::none()
            }
            VibeLoginEvent::ApiKeyVisibilityToggled => {
                if let Some(login) = app.vibe_login.as_mut() {
                    login.toggle_api_key_visibility();
                }
                Task::none()
            }
            VibeLoginEvent::LabelChanged(label) => {
                if let Some(login) = app.vibe_login.as_mut() {
                    login.update_label(label);
                }
                Task::none()
            }
            VibeLoginEvent::Saved => {
                let Some(login) = app.vibe_login.as_mut() else {
                    return Task::none();
                };
                let flow_id = login.account_id.clone();
                match vibe::login::save(&app.config, login) {
                    Ok(managed_account) => {
                        let account_id = managed_account.id.clone();
                        let selected_account_id = account_id.clone();
                        let task = apply_login_success(
                            app,
                            ProviderId::Vibe,
                            &flow_id,
                            account_id,
                            move |config| {
                                vibe::account::apply_login_account(config, managed_account);
                                select_account_after_login(
                                    config,
                                    ProviderId::Vibe,
                                    selected_account_id,
                                );
                            },
                        );
                        app.vibe_login_handle = None;
                        app.vibe_login = None;
                        task
                    }
                    Err(_) => Task::none(),
                }
            }
        }
    }
}
