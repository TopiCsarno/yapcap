use super::*;

#[test]
fn panel_button_size_stays_fixed_with_multiple_stored_accounts() {
    let core = cosmic::Core::default();
    let mut config = Config {
        panel_codex_account_ids: vec!["codex-1".to_string()],
        ..Config::default()
    };
    let mut one_account = AppState::empty();
    one_account.upsert_account(ProviderAccountRuntimeState::empty(
        ProviderId::Codex,
        "codex-1",
        "Codex 1",
    ));
    let mut two_accounts = one_account.clone();
    two_accounts.upsert_account(ProviderAccountRuntimeState::empty(
        ProviderId::Codex,
        "codex-2",
        "Codex 2",
    ));

    for style in [
        PanelIconStyle::LogoAndBars,
        PanelIconStyle::BarsOnly,
        PanelIconStyle::LogoAndPercent,
        PanelIconStyle::PercentOnly,
    ] {
        config.panel_icon_style = style;
        assert_eq!(
            panel_button_size(&core, &one_account, &config),
            panel_button_size(&core, &two_accounts, &config)
        );
        assert_eq!(
            panel_button_size(&core, &one_account, &config),
            applet_button_size(&core, percent_options(style))
        );
    }
}

#[test]
fn panel_cells_skip_unknown_flagged_accounts() {
    let state = AppState::empty();
    let config = Config {
        panel_codex_account_ids: vec!["unknown".to_string()],
        ..Config::default()
    };

    assert!(panel_cells(&state, &config).is_empty());
    let core = cosmic::Core::default();
    assert_eq!(
        panel_button_size(&core, &state, &config),
        applet_fallback_button_size(&core)
    );
}

#[test]
fn panel_cells_show_active_account_first_and_skip_hidden_providers() {
    let mut state = AppState::empty();
    for id in ["codex-1", "codex-2"] {
        state.upsert_account(ProviderAccountRuntimeState::empty(
            ProviderId::Codex,
            id,
            id,
        ));
    }
    state
        .provider_mut(ProviderId::Codex)
        .unwrap()
        .selected_account_ids = vec!["codex-2".to_string()];
    let mut config = Config::default();
    let ids = |config: &Config| {
        panel_cells(&state, config)
            .iter()
            .map(|cell| cell.account.account_id.clone())
            .collect::<Vec<_>>()
    };

    assert_eq!(ids(&config), ["codex-2"]);
    assert_eq!(
        panel_cells(&state, &config)[0].layout,
        AppletBarLayout::two_bar(0.0, 0.0)
    );

    config.panel_codex_account_ids = vec!["codex-1".to_string()];
    assert_eq!(ids(&config), ["codex-2", "codex-1"]);

    config.panel_hidden_providers.insert(ProviderId::Codex);
    assert!(ids(&config).is_empty());
    let core = cosmic::Core::default();
    assert_eq!(
        panel_button_size(&core, &state, &config),
        applet_fallback_button_size(&core)
    );
}

#[test]
fn panel_cells_skip_disabled_providers() {
    let mut state = AppState::empty();
    state.upsert_provider(ProviderRuntimeState::disabled(ProviderId::Codex));
    state.upsert_account(ProviderAccountRuntimeState::empty(
        ProviderId::Codex,
        "codex-1",
        "Codex",
    ));

    let config = Config {
        panel_codex_account_ids: vec!["codex-1".to_string()],
        ..Config::default()
    };
    assert!(panel_cells(&state, &config).is_empty());
}

#[test]
fn panel_cells_follow_provider_and_account_order_not_flag_order() {
    let mut state = AppState::empty();
    let mut config = Config::default();
    for provider in ProviderId::ALL.into_iter().rev() {
        for id in ["second", "first"] {
            state.upsert_account(ProviderAccountRuntimeState::empty(provider, id, id));
        }
        *config.panel_account_ids_mut(provider) = vec![
            "first".to_string(),
            "unknown".to_string(),
            "second".to_string(),
            "first".to_string(),
        ];
    }

    let cells = panel_cells(&state, &config);
    let identities = cells
        .iter()
        .map(|cell| (cell.account.provider, cell.account.account_id.as_str()))
        .collect::<Vec<_>>();
    let expected = ProviderId::ALL
        .into_iter()
        .flat_map(|provider| [(provider, "second"), (provider, "first")])
        .collect::<Vec<_>>();
    assert_eq!(identities, expected);
}

#[test]
fn panel_button_size_grows_with_flagged_accounts() {
    let core = cosmic::Core::default();
    let state = state_with_account_percents(&[30.0, 60.0, 90.0]);
    let (major, minor) = core.applet.suggested_padding(false);
    let padding = f32::from(
        2 * if core.applet.is_horizontal() {
            major
        } else {
            minor
        },
    );
    for style in [
        PanelIconStyle::LogoAndBars,
        PanelIconStyle::BarsOnly,
        PanelIconStyle::LogoAndPercent,
        PanelIconStyle::PercentOnly,
    ] {
        let mut config = Config {
            panel_icon_style: style,
            ..Config::default()
        };
        let (single_width, height) = applet_button_size(&core, percent_options(style));
        let step = single_width - padding + crate::app::APPLET_CELL_SPACING;
        let mut expected_width = single_width;
        for id in ["codex-0", "codex-1", "codex-2"] {
            config.panel_codex_account_ids.push(id.to_string());
            assert_eq!(
                panel_button_size(&core, &state, &config),
                (expected_width, height)
            );
            expected_width += step;
        }
    }
}

#[test]
fn panel_suggested_bounds_track_panel_cells_and_empty_fallback() {
    let mut app = test_app(None);
    app.state = state_with_account_percents(&[30.0, 60.0]);
    app.config.panel_codex_account_ids = vec!["codex-0".to_string(), "codex-1".to_string()];
    app.sync_panel_suggested_bounds();
    let (width, height) = panel_button_size(&app.core, &app.state, &app.config);
    assert_eq!(
        app.core.applet.suggested_bounds,
        Some(cosmic::iced::Size::new(width, height))
    );

    app.config.panel_codex_account_ids.clear();
    app.config.panel_hidden_providers.insert(ProviderId::Codex);
    app.sync_panel_suggested_bounds();
    let (width, height) = applet_fallback_button_size(&app.core);
    assert_eq!(
        app.core.applet.suggested_bounds,
        Some(cosmic::iced::Size::new(width, height))
    );
}

#[test]
fn panel_cells_use_first_panel_window_and_global_amount_format() {
    let mut state = AppState::empty();
    let mut account = ProviderAccountRuntimeState::empty(ProviderId::Codex, "codex-1", "Codex");
    account.snapshot = Some(UsageSnapshot {
        provider: ProviderId::Codex,
        source: "test".to_string(),
        updated_at: Utc::now(),
        headline: UsageHeadline(0),
        windows: vec![
            UsageWindow {
                label: "Session".to_string(),
                used_percent: 86.5,
                reset_at: None,
                window_seconds: None,
                reset_description: None,
                group: None,
            },
            UsageWindow {
                label: "Weekly".to_string(),
                used_percent: 42.0,
                reset_at: None,
                window_seconds: None,
                reset_description: None,
                group: None,
            },
        ],
        provider_cost: None,
        extra_usage: None,
        identity: ProviderIdentity::default(),
    });

    state
        .provider_mut(ProviderId::Codex)
        .unwrap()
        .selected_account_ids = vec!["codex-1".to_string()];
    state.upsert_account(account);

    let mut config = Config {
        panel_codex_account_ids: vec!["codex-1".to_string()],
        usage_amount_format: UsageAmountFormat::Used,
        ..Config::default()
    };
    let percents_used = panel_cells(&state, &config)[0].layout;
    assert_eq!(percents_used.primary, 86.5);
    assert_eq!(percents_used.secondary, Some(42.0));

    config.usage_amount_format = UsageAmountFormat::Left;
    let percents_left = panel_cells(&state, &config)[0].layout;
    assert_eq!(percents_left.primary, 13.5);
}

#[test]
fn panel_cells_use_each_flagged_account_without_changing_popup_selection() {
    let state = state_with_account_percents(&[30.0, 90.0]);
    let config = Config {
        panel_codex_account_ids: vec!["codex-1".to_string(), "codex-0".to_string()],
        usage_amount_format: UsageAmountFormat::Used,
        ..Config::default()
    };

    let cells = panel_cells(&state, &config);

    assert_eq!(cells[0].layout.primary, 30.0);
    assert_eq!(cells[1].layout.primary, 90.0);
    assert_eq!(
        state.active_account(ProviderId::Codex).unwrap().account_id,
        "codex-0"
    );
}

#[test]
fn panel_cells_fall_back_to_each_providers_legacy_snapshot() {
    let mut state = state_with_account_percents(&[30.0, 90.0]);
    let legacy = state.provider_accounts[1].snapshot.take();
    state
        .provider_mut(ProviderId::Codex)
        .unwrap()
        .legacy_display_snapshot = legacy;
    let mut other_legacy = state.provider_accounts[0].snapshot.clone().unwrap();
    other_legacy.provider = ProviderId::Minimax;
    other_legacy.windows[0].used_percent = 60.0;
    state
        .provider_mut(ProviderId::Minimax)
        .unwrap()
        .legacy_display_snapshot = Some(other_legacy);
    state.upsert_account(ProviderAccountRuntimeState::empty(
        ProviderId::Minimax,
        "minimax-0",
        "Minimax",
    ));
    let config = Config {
        panel_codex_account_ids: vec!["codex-0".to_string(), "codex-1".to_string()],
        panel_minimax_account_ids: vec!["minimax-0".to_string()],
        usage_amount_format: UsageAmountFormat::Used,
        ..Config::default()
    };

    let cells = panel_cells(&state, &config);

    assert_eq!(
        cells
            .iter()
            .map(|cell| cell.layout.primary)
            .collect::<Vec<_>>(),
        [30.0, 90.0, 60.0]
    );
}

fn state_with_account_percents(percents: &[f32]) -> AppState {
    let mut state = AppState::empty();
    let selected_account_ids = percents
        .iter()
        .enumerate()
        .map(|(i, _)| format!("codex-{i}"))
        .collect::<Vec<_>>();
    state
        .provider_mut(ProviderId::Codex)
        .unwrap()
        .selected_account_ids = selected_account_ids;

    for (i, percent) in percents.iter().enumerate() {
        let id = format!("codex-{i}");
        let mut account =
            ProviderAccountRuntimeState::empty(ProviderId::Codex, id.clone(), "Codex");
        account.snapshot = Some(UsageSnapshot {
            provider: ProviderId::Codex,
            source: "test".to_string(),
            updated_at: Utc::now(),
            headline: UsageHeadline(0),
            windows: vec![UsageWindow {
                label: "Session".to_string(),
                used_percent: *percent,
                reset_at: None,
                window_seconds: None,
                reset_description: None,
                group: None,
            }],
            provider_cost: None,
            extra_usage: None,
            identity: ProviderIdentity::default(),
        });
        state.upsert_account(account);
    }

    state
}

fn grouped_state(provider: ProviderId, id: &str, windows: Vec<UsageWindow>) -> AppState {
    let mut account = ProviderAccountRuntimeState::empty(provider, id, "Account");
    account.snapshot = Some(UsageSnapshot {
        provider,
        source: "test".to_string(),
        updated_at: Utc::now(),
        headline: UsageHeadline(0),
        windows,
        provider_cost: None,
        extra_usage: None,
        identity: ProviderIdentity::default(),
    });
    let mut state = AppState::empty();
    state.provider_mut(provider).unwrap().enabled = true;
    state.upsert_account(account);
    state
}

fn grouped(label: &str, group: &str, used: f32, secs: i64) -> UsageWindow {
    UsageWindow {
        label: label.to_string(),
        used_percent: used,
        reset_at: None,
        window_seconds: Some(secs),
        reset_description: None,
        group: Some(group.to_string()),
    }
}

fn two_group_windows() -> Vec<UsageWindow> {
    vec![
        grouped("Weekly Limit", "Gemini Models", 20.0, 7 * 24 * 3600),
        grouped("Five Hour Limit", "Gemini Models", 10.0, 5 * 3600),
        grouped("Weekly Limit", "Claude and GPT models", 80.0, 7 * 24 * 3600),
        grouped("Five Hour Limit", "Claude and GPT models", 60.0, 5 * 3600),
    ]
}

#[test]
fn antigravity_panel_cell_follows_pinned_group_and_ignores_stale_pin() {
    let state = grouped_state(ProviderId::Antigravity, "ag-1", two_group_windows());
    let mut config = Config {
        panel_antigravity_account_ids: vec!["ag-1".to_string()],
        ..Config::default()
    };

    let auto = panel_cells(&state, &config);
    assert_eq!(auto[0].layout.primary, 60.0);
    assert_eq!(auto[0].layout.secondary, Some(80.0));

    config.toggle_pinned_quota_group(ProviderId::Antigravity, "Gemini Models");
    let pinned = panel_cells(&state, &config);
    assert_eq!(pinned[0].layout.primary, 10.0);
    assert_eq!(pinned[0].layout.secondary, Some(20.0));

    config.pinned_quota_groups.clear();
    config.toggle_pinned_quota_group(ProviderId::Antigravity, "Gone");
    let stale = panel_cells(&state, &config);
    assert_eq!(stale[0].layout.primary, 60.0);
}

#[test]
fn zai_panel_cell_uses_generic_group_selection_and_pin() {
    let state = grouped_state(ProviderId::Zai, "zai-1", two_group_windows());
    let mut config = Config {
        panel_zai_account_ids: vec!["zai-1".to_string()],
        ..Config::default()
    };

    assert_eq!(panel_cells(&state, &config)[0].layout.primary, 60.0);

    config.toggle_pinned_quota_group(ProviderId::Zai, "Gemini Models");
    let pinned = panel_cells(&state, &config);
    assert_eq!(pinned[0].layout.primary, 10.0);
    assert_eq!(pinned[0].layout.secondary, Some(20.0));
}

#[test]
fn panel_button_size_uses_worst_case_value_text_for_every_cell() {
    let core = cosmic::Core::default();
    let empty = state_with_account_percents(&[0.0, 0.0]);
    let filled = state_with_account_percents(&[100.0, 100.0]);
    let mut previous_width = 0.0;
    for value_display in [
        PanelValueDisplay::Percent,
        PanelValueDisplay::Amount,
        PanelValueDisplay::Both,
    ] {
        let config = Config {
            panel_icon_style: PanelIconStyle::PercentOnly,
            panel_value_display: value_display,
            panel_codex_account_ids: vec!["codex-0".to_string(), "codex-1".to_string()],
            ..Config::default()
        };
        let width = panel_button_size(&core, &empty, &config).0;
        assert_eq!(width, panel_button_size(&core, &filled, &config).0);
        assert!(width > previous_width);
        previous_width = width;
    }
}

#[test]
fn hiding_a_provider_persists_and_resizes_the_panel() {
    let _env = crate::test_support::test_env();
    let mut app = test_app(None);
    app.state = state_with_account_percents(&[30.0]);
    persist_config(&mut app);
    let shown = panel_button_size(&app.core, &app.state, &app.config);

    let _ = app.handle_message(Message::SetProviderShownInPanel(ProviderId::Codex, false));

    assert!(!app.config.provider_shown_in_panel(ProviderId::Codex));
    assert_eq!(
        app.core.applet.suggested_bounds,
        Some(cosmic::iced::Size::from(applet_fallback_button_size(
            &app.core
        )))
    );

    let _ = app.handle_message(Message::SetProviderShownInPanel(ProviderId::Codex, true));

    assert!(app.config.provider_shown_in_panel(ProviderId::Codex));
    assert_eq!(
        app.core.applet.suggested_bounds,
        Some(cosmic::iced::Size::from(shown))
    );
}

#[test]
fn set_up_provider_enables_it_and_opens_its_accounts() {
    let _env = crate::test_support::test_env();
    let mut app = test_app(None);
    let _ = app.handle_message(Message::SetProviderEnabled(ProviderId::Zai, false));

    let _ = app.handle_message(Message::SetUpProvider(ProviderId::Zai));

    assert!(app.state.provider(ProviderId::Zai).unwrap().enabled);
    assert_eq!(app.popup_route, PopupRoute::ManageAccounts(ProviderId::Zai));
}
