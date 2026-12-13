// SPDX-License-Identifier: MPL-2.0

use super::{
    Message, PROVIDER_GROUP_PADDING, PROVIDER_GROUP_SPACING, apply_alpha, badge_neutral_soft,
    badge_with_tooltip, component_card_background, component_container_style,
    component_hover_color, component_on_color,
};
use crate::fl;
use crate::model::ProviderId;
use cosmic::Element;
use cosmic::iced::widget::{column, container, row};
use cosmic::iced::{Alignment, Background, Color, Length};
use cosmic::widget;

const PIN_ICON_SIZE: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum GroupPanelState {
    Inactive,
    AutoSelected,
    Pinned,
}

pub(super) fn usage_group_card(
    provider: ProviderId,
    group: &str,
    sections: Vec<Element<'static, Message>>,
    pinnable: bool,
    panel_state: GroupPanelState,
) -> Element<'static, Message> {
    let header: Element<'static, Message> = if pinnable {
        let mut header_row = row![
            widget::text(group.to_string()).size(18),
            cosmic::iced::widget::Space::new().width(Length::Fill),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill);
        if panel_state == GroupPanelState::AutoSelected {
            header_row = header_row.push(badge_with_tooltip(
                badge_neutral_soft(fl!("quota-group-in-panel")),
                fl!("quota-group-in-panel-tooltip"),
            ));
        }
        header_row = header_row.push(group_pin_button(
            provider,
            group,
            panel_state == GroupPanelState::Pinned,
        ));
        header_row.into()
    } else {
        widget::text(group.to_string()).size(18).into()
    };

    let mut content = column![header]
        .spacing(PROVIDER_GROUP_SPACING)
        .width(Length::Fill);
    for section in sections {
        content = content.push(section);
    }
    container(content)
        .width(Length::Fill)
        .padding(PROVIDER_GROUP_PADDING / 2.0)
        .style(move |theme| group_card_style(theme, panel_state))
        .into()
}

fn pin_svg(is_pinned: bool) -> Element<'static, Message> {
    let handle = widget::icon::from_name("pin-symbolic")
        .icon()
        .into_svg_handle()
        .unwrap_or_else(|| widget::svg::Handle::from_memory(Vec::new()));
    widget::Svg::new(handle)
        .symbolic(true)
        .class(cosmic::theme::Svg::custom(move |theme| {
            let color = if is_pinned {
                theme.cosmic().accent.base.into()
            } else {
                apply_alpha(component_on_color(theme), 0.55)
            };
            widget::svg::Style { color: Some(color) }
        }))
        .width(Length::Fixed(PIN_ICON_SIZE))
        .height(Length::Fixed(PIN_ICON_SIZE))
        .into()
}

fn group_pin_button(
    provider: ProviderId,
    group: &str,
    is_pinned: bool,
) -> Element<'static, Message> {
    let tooltip = if is_pinned {
        fl!("unpin-quota-group-tooltip")
    } else {
        fl!("pin-quota-group-tooltip")
    };
    let button_content: Element<'static, Message> = if is_pinned {
        row![
            pin_svg(true),
            widget::text(fl!("quota-group-pinned")).size(12),
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .into()
    } else {
        pin_svg(false)
    };
    let padding = if is_pinned { [3, 7] } else { [5, 5] };
    let button = widget::button::custom(button_content)
        .padding(padding)
        .class(group_pin_button_class(is_pinned))
        .on_press(Message::TogglePinnedQuotaGroup(provider, group.to_string()));
    widget::tooltip::tooltip(
        button,
        widget::text(tooltip).size(12),
        widget::tooltip::Position::Top,
    )
    .into()
}

fn group_pin_button_class(is_pinned: bool) -> cosmic::theme::Button {
    cosmic::theme::Button::Custom {
        active: Box::new(move |_focused, theme| group_pin_button_style(theme, is_pinned, false)),
        disabled: Box::new(move |theme| group_pin_button_style(theme, is_pinned, false)),
        hovered: Box::new(move |_focused, theme| group_pin_button_style(theme, is_pinned, true)),
        pressed: Box::new(move |_focused, theme| group_pin_button_style(theme, is_pinned, true)),
    }
}

fn group_pin_button_style(
    theme: &cosmic::Theme,
    is_pinned: bool,
    hovered: bool,
) -> widget::button::Style {
    let cosmic = theme.cosmic();
    let mut style = widget::button::Style::new();
    style.border_radius = cosmic.corner_radii.radius_s.into();
    if is_pinned {
        let accent: Color = cosmic.accent.base.into();
        style.background = Some(Background::Color(apply_alpha(
            accent,
            if hovered { 0.26 } else { 0.16 },
        )));
        style.border_width = 1.0;
        style.border_color = accent;
        style.icon_color = Some(accent);
        style.text_color = Some(accent);
    } else {
        style.background = hovered.then(|| Background::Color(component_hover_color(theme)));
        let color = apply_alpha(component_on_color(theme), if hovered { 0.9 } else { 0.55 });
        style.icon_color = Some(color);
        style.text_color = Some(color);
    }
    style
}

fn group_card_style(
    theme: &cosmic::Theme,
    panel_state: GroupPanelState,
) -> widget::container::Style {
    let cosmic = theme.cosmic();
    let accent: Color = cosmic.accent.base.into();
    let mut style = component_container_style(theme);
    style.background = Some(component_card_background(theme));
    style.border.radius = cosmic.corner_radii.radius_m.into();
    match panel_state {
        GroupPanelState::Pinned => {
            style.border.width = 2.0;
            style.border.color = accent;
        }
        GroupPanelState::AutoSelected => {
            style.border.width = 1.5;
            style.border.color = apply_alpha(accent, 0.55);
        }
        GroupPanelState::Inactive => {
            style.border.width = 1.0;
            style.border.color = cosmic
                .background(theme.transparent)
                .component
                .divider
                .into();
        }
    }
    style.text_color = None;
    style.icon_color = None;
    style.snap = false;
    style
}
