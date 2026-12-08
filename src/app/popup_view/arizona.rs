// SPDX-License-Identifier: MPL-2.0

use super::{
    Alignment, Element, Message, ProviderId, fl, provider_icon_handle, provider_icon_variant, row,
    settings_block, widget,
};
use crate::app::arizona::{DashboardState, RefreshError};

pub(super) fn provider_view(dashboard: &DashboardState) -> Element<'static, Message> {
    let mut content = cosmic::iced::widget::column![].spacing(8);
    if let Some((usage, captured)) = dashboard.snapshot {
        let used = dollar_amount(usage.used_cents);
        let allowance = dollar_amount(usage.allowance_cents);
        let date = captured
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M")
            .to_string();
        content = content
            .push(widget::text(fl!("arizona-usage", used = used, allowance = allowance)).size(14));
        content = content.push(widget::text(fl!("arizona-captured", date = date)).size(12));
    }
    let hint = match (dashboard.waiting, dashboard.error) {
        (true, _) => fl!("arizona-waiting"),
        (_, Some(RefreshError::Launch)) => fl!("arizona-launch-error"),
        (_, Some(RefreshError::Timeout)) => fl!("arizona-timeout"),
        (_, Some(RefreshError::Unreadable)) => fl!("arizona-unreadable"),
        (_, Some(RefreshError::MultipleWorkspaces)) => fl!("arizona-multiple-workspaces"),
        _ => fl!("arizona-browser-hint"),
    };
    content = content.push(widget::text(hint).size(12));
    if dashboard.setup_error {
        content = content.push(widget::text(fl!("arizona-browser-setup-error")).size(12));
    }
    let refresh = if dashboard.waiting {
        widget::button::standard(fl!("arizona-cancel-refresh")).on_press_maybe(
            dashboard
                .cancel
                .as_ref()
                .map(|_| Message::CancelArizonaRefresh),
        )
    } else {
        widget::button::standard(fl!("arizona-refresh")).on_press(Message::RefreshArizona)
    };
    content = content.push(
        row![
            refresh,
            widget::button::standard(fl!("arizona-browser-setup"))
                .on_press(Message::OpenArizonaBrowserSetup),
        ]
        .spacing(8),
    );
    let title = row![
        widget::icon::icon(provider_icon_handle(
            ProviderId::Arizona,
            provider_icon_variant()
        ))
        .size(22),
        widget::text(ProviderId::Arizona.label()).size(18)
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    settings_block(title.into(), content)
}

fn dollar_amount(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}
