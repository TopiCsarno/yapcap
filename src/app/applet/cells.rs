use super::{
    AppletBarLayout, PanelDisplayOptions, applet_bar_layout, applet_button_size,
    applet_fallback_button_size, applet_fallback_indicator, applet_indicator, applet_paddings,
    applet_value_text,
};
use crate::app::{
    APPLET_CELL_SPACING, Alignment, AppState, Config, Element, Message, ProviderId, row,
};
use crate::model::ProviderAccountRuntimeState;

pub(in crate::app) struct PanelCell<'a> {
    pub account: &'a ProviderAccountRuntimeState,
    pub layout: AppletBarLayout,
    pub value_text: String,
}

pub(in crate::app) fn panel_cells<'a>(state: &'a AppState, config: &Config) -> Vec<PanelCell<'a>> {
    let now = chrono::Utc::now();
    let mut cells = Vec::new();
    for provider in ProviderId::ALL {
        let Some(runtime) = state.provider(provider).filter(|runtime| runtime.enabled) else {
            continue;
        };
        for account in panel_accounts(state, config, provider) {
            let snapshot = account
                .snapshot
                .as_ref()
                .or(runtime.legacy_display_snapshot.as_ref());
            cells.push(PanelCell {
                account,
                value_text: applet_value_text(
                    snapshot,
                    config.pinned_quota_group(provider),
                    now,
                    config.usage_amount_format,
                    config.panel_value_display,
                ),
                layout: applet_bar_layout(
                    snapshot.and_then(|snapshot| {
                        snapshot.applet_windows_for_group(config.pinned_quota_group(provider))
                    }),
                    now,
                    config.usage_amount_format,
                ),
            });
        }
    }
    cells
}

fn panel_accounts<'a>(
    state: &'a AppState,
    config: &Config,
    provider: ProviderId,
) -> Vec<&'a ProviderAccountRuntimeState> {
    let active_id = state
        .active_account(provider)
        .map(|account| account.account_id.as_str());
    let mut accounts: Vec<_> = state
        .accounts_for(provider)
        .into_iter()
        .filter(|account| config.account_shown_in_panel(provider, &account.account_id, active_id))
        .collect();
    accounts.sort_by_key(|account| Some(account.account_id.as_str()) != active_id);
    accounts
}

pub(in crate::app) fn panel_indicator<'a>(
    state: &AppState,
    config: &Config,
    core: &cosmic::Core,
) -> Element<'a, Message> {
    let cells = panel_cells(state, config);
    let options = PanelDisplayOptions::from_config(config);
    let indicator = |cell: &PanelCell<'_>| {
        applet_indicator(
            cell.account.provider,
            config.provider_icon_style,
            cell.layout,
            cell.value_text.clone(),
            options,
            core,
        )
    };
    match cells.as_slice() {
        [] => applet_fallback_indicator(core),
        [cell] => indicator(cell),
        _ => row(cells.iter().map(indicator))
            .spacing(APPLET_CELL_SPACING)
            .align_y(Alignment::Center)
            .into(),
    }
}

pub(in crate::app) fn panel_button_size(
    core: &cosmic::Core,
    state: &AppState,
    config: &Config,
) -> (f32, f32) {
    panel_cells_size(
        core,
        PanelDisplayOptions::from_config(config),
        panel_cells(state, config).len(),
    )
}

pub(super) fn panel_cells_size(
    core: &cosmic::Core,
    options: PanelDisplayOptions,
    count: usize,
) -> (f32, f32) {
    if count == 0 {
        return applet_fallback_button_size(core);
    }
    let (single_width, height) = applet_button_size(core, options);
    let (horizontal_padding, _) = applet_paddings(core);
    let cell_width = single_width - f32::from(2 * horizontal_padding);
    let width = (1..count).fold(single_width, |width, _| {
        width + cell_width + APPLET_CELL_SPACING
    });
    (width, height)
}
