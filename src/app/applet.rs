use super::provider_assets::app_icon_handle;
use super::{
    APPLET_BAR_WIDTH_HEIGHT_MULTIPLIER, APPLET_ICON_GAP, APPLET_PERCENT_CELL_HORIZONTAL_PAD,
    APPLET_PERCENT_GLYPH_WIDTH, Alignment, AppModel, AppState, Config, CosmicButton,
    CosmicConfigEntry, Element, Length, Limits, Message, PanelIconStyle, ProviderId, Size,
    UsageAmountFormat, progress_bar, provider_icon_handle, provider_icon_variant, row,
    usage_display, widget,
};
use crate::model::AppletWindows;

const APPLET_PRIMARY_BAR_GIRTH: f32 = 6.0;
const APPLET_SECONDARY_BAR_GIRTH: f32 = 3.0;
const APPLET_BAR_SPACING: f32 = 3.0;
const APPLET_BAR_STACK_HEIGHT: f32 =
    APPLET_PRIMARY_BAR_GIRTH + APPLET_BAR_SPACING + APPLET_SECONDARY_BAR_GIRTH;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct AppletBarLayout {
    pub primary: f32,
    pub secondary: Option<f32>,
}

impl AppletBarLayout {
    fn empty_two_bar() -> Self {
        Self {
            primary: 0.0,
            secondary: Some(0.0),
        }
    }

    pub(super) fn single_bar(primary: f32) -> Self {
        Self {
            primary,
            secondary: None,
        }
    }

    pub(super) fn two_bar(primary: f32, secondary: f32) -> Self {
        Self {
            primary,
            secondary: Some(secondary),
        }
    }
}

pub(crate) fn applet_settings() -> cosmic::app::Settings {
    let preview_core = cosmic::Core::default();
    let config = crate::config::cosmic_config_context(
        <AppModel as cosmic::Application>::APP_ID,
        Config::VERSION,
    )
    .ok()
    .map(|ctx| match Config::get_entry(&ctx) {
        Ok(cfg) | Err((_, cfg)) => cfg,
    })
    .unwrap_or_default();
    let detection = crate::detection::startup_snapshot(crate::config::host_user_home_dir());
    let no_enabled_provider_has_usage = ProviderId::ALL.iter().all(|&p| {
        !crate::provider_enablement::provider_enabled(&config, &detection, p)
            || (config.selected_account_ids(p).is_empty()
                && !(p == ProviderId::Arizona && config.selected_provider == p))
    });
    let (width, height) = if no_enabled_provider_has_usage {
        applet_fallback_button_size(&preview_core)
    } else {
        applet_button_size(&preview_core, config.panel_icon_style)
    };

    cosmic::app::Settings::default()
        .size(Size::new(width, height))
        .size_limits(
            Limits::NONE
                .min_width(width)
                .max_width(width)
                .min_height(height)
                .max_height(height),
        )
        .resizable(None)
        .client_decorations(false)
        .default_text_size(14.0)
        .transparent(true)
}

pub(super) fn applet_indicator(app: &AppModel) -> Element<'static, Message> {
    let selected_provider = app.selected_provider;
    let usage_amount_format = app.config.usage_amount_format;
    let (suggested_w, suggested_h) = app.core.applet.suggested_size(false);
    let compact_px = suggested_w.min(suggested_h);
    let logo_size_px = compact_px.saturating_sub(8).max(11);
    let logo_size = f32::from(logo_size_px);
    let bar_width = applet_bar_width(suggested_w, suggested_h);
    let (layout, percent) = if selected_provider == ProviderId::Arizona {
        let percent = app.arizona_dashboard.panel_percent(usage_amount_format);
        (
            AppletBarLayout::single_bar(percent.unwrap_or_default()),
            percent,
        )
    } else {
        let layout =
            selected_provider_bar_layout(&app.state, selected_provider, usage_amount_format);
        (layout, Some(layout.primary))
    };
    let bars = applet_bar_column(layout, bar_width);
    let percent = account_percent(percent);

    match app.config.panel_icon_style {
        PanelIconStyle::LogoAndBars => row![
            provider_logo(selected_provider, logo_size_px, logo_size),
            bars,
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
        PanelIconStyle::BarsOnly => bars,
        PanelIconStyle::LogoAndPercent => row![
            provider_logo(selected_provider, logo_size_px, logo_size),
            percent,
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .into(),
        PanelIconStyle::PercentOnly => percent,
    }
}

pub(super) fn provider_logo<'a>(
    provider: ProviderId,
    logo_size_px: u16,
    logo_size: f32,
) -> Element<'a, Message> {
    widget::icon::icon(provider_icon_handle(provider, provider_icon_variant()))
        .size(logo_size_px)
        .width(Length::Fixed(logo_size))
        .height(Length::Fixed(logo_size))
        .into()
}

pub(super) fn panel_fallback_active(state: &AppState, selected_provider: ProviderId) -> bool {
    if selected_provider == ProviderId::Arizona
        && state
            .provider(ProviderId::Arizona)
            .is_some_and(|provider| provider.enabled)
    {
        return false;
    }
    !state.provider_accounts.iter().any(|account| {
        state
            .provider(account.provider)
            .is_some_and(|provider| provider.enabled)
    })
}

pub(super) fn applet_fallback_indicator<'a>(core: &cosmic::Core) -> Element<'a, Message> {
    let icon_px = applet_fallback_icon_px(core);
    let icon_size = f32::from(icon_px);
    widget::icon::icon(app_icon_handle())
        .size(icon_px)
        .width(Length::Fixed(icon_size))
        .height(Length::Fixed(icon_size))
        .into()
}

pub(super) fn applet_fallback_button_size(core: &cosmic::Core) -> (f32, f32) {
    let (_, suggested_h) = core.applet.suggested_size(false);
    let (horizontal_padding, vertical_padding) = applet_paddings(core);
    let width = f32::from(applet_fallback_icon_px(core)) + f32::from(2 * horizontal_padding);
    let height = f32::from(suggested_h + 2 * vertical_padding);

    (width, height)
}

fn applet_fallback_icon_px(core: &cosmic::Core) -> u16 {
    let (suggested_w, suggested_h) = core.applet.suggested_size(false);
    suggested_w.min(suggested_h)
}

pub(super) fn panel_button_size(
    core: &cosmic::Core,
    state: &AppState,
    selected_provider: ProviderId,
    style: PanelIconStyle,
) -> (f32, f32) {
    if panel_fallback_active(state, selected_provider) {
        applet_fallback_button_size(core)
    } else {
        applet_button_size(core, style)
    }
}

pub(super) fn applet_button<'a>(
    core: &cosmic::Core,
    (width, height): (f32, f32),
    content: impl Into<Element<'a, Message>>,
) -> widget::Button<'a, Message> {
    let (horizontal_padding, _) = applet_paddings(core);

    widget::button::custom(
        widget::layer_container(content)
            .padding(cosmic::iced::Padding::from([0, horizontal_padding]))
            .align_y(cosmic::iced::alignment::Vertical::Center.into()),
    )
    .padding(0)
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .class(CosmicButton::AppletIcon)
}

pub(super) fn applet_button_size(core: &cosmic::Core, style: PanelIconStyle) -> (f32, f32) {
    let (suggested_w, suggested_h) = core.applet.suggested_size(false);
    let (horizontal_padding, vertical_padding) = applet_paddings(core);
    let compact_px = suggested_w.min(suggested_h);
    let logo_width = f32::from(compact_px.saturating_sub(8).max(11));
    let bar_width = applet_bar_width(suggested_w, suggested_h);
    let content_width = match style {
        PanelIconStyle::LogoAndBars => logo_width + APPLET_ICON_GAP + bar_width,
        PanelIconStyle::BarsOnly => bar_width,
        PanelIconStyle::LogoAndPercent => {
            logo_width + APPLET_ICON_GAP + applet_percent_cell_width()
        }
        PanelIconStyle::PercentOnly => applet_percent_cell_width(),
    };
    let width = content_width + f32::from(2 * horizontal_padding);
    let height = f32::from(suggested_h + 2 * vertical_padding);

    (width, height)
}

fn applet_paddings(core: &cosmic::Core) -> (u16, u16) {
    let (major_padding, minor_padding) = core.applet.suggested_padding(false);
    if core.applet.is_horizontal() {
        (major_padding, minor_padding)
    } else {
        (minor_padding, major_padding)
    }
}

pub(super) fn applet_bar_width(suggested_w: u16, suggested_h: u16) -> f32 {
    let min_width = suggested_h.saturating_mul(APPLET_BAR_WIDTH_HEIGHT_MULTIPLIER);

    f32::from(suggested_w.max(min_width))
}

pub(super) fn applet_percent_text(percent: f32) -> String {
    format!("{percent:.1}%")
}

pub(super) fn applet_percent_cell_width() -> f32 {
    let n_chars = u8::try_from(applet_percent_text(100.0).chars().count()).unwrap_or(u8::MAX);
    f32::from(n_chars) * APPLET_PERCENT_GLYPH_WIDTH + APPLET_PERCENT_CELL_HORIZONTAL_PAD
}

pub(super) fn applet_percent_cell_alignment() -> Alignment {
    Alignment::Start
}

fn applet_bar_column(layout: AppletBarLayout, bar_width: f32) -> Element<'static, Message> {
    let primary = progress_bar(0.0..=100.0, layout.primary)
        .girth(Length::Fixed(APPLET_PRIMARY_BAR_GIRTH))
        .length(Length::Fixed(bar_width));
    let content: Element<'static, Message> = match layout.secondary {
        Some(secondary) => cosmic::iced::widget::column![
            primary,
            progress_bar(0.0..=100.0, secondary)
                .girth(Length::Fixed(APPLET_SECONDARY_BAR_GIRTH))
                .length(Length::Fixed(bar_width)),
        ]
        .spacing(APPLET_BAR_SPACING)
        .width(Length::Fixed(bar_width))
        .into(),
        None => primary.into(),
    };

    widget::container(content)
        .width(Length::Fixed(bar_width))
        .height(Length::Fixed(APPLET_BAR_STACK_HEIGHT))
        .align_y(cosmic::iced::alignment::Vertical::Center)
        .into()
}

fn account_percent(percent: Option<f32>) -> Element<'static, Message> {
    let label = percent.map_or_else(|| "—".to_owned(), applet_percent_text);
    widget::container(widget::text(label).size(13))
        .width(Length::Fixed(applet_percent_cell_width()))
        .align_x(applet_percent_cell_alignment())
        .into()
}

pub(super) fn selected_provider_bar_layout(
    state: &AppState,
    selected_provider: ProviderId,
    usage_amount_format: UsageAmountFormat,
) -> AppletBarLayout {
    let now = chrono::Utc::now();
    let snapshot = state
        .active_account(selected_provider)
        .and_then(|account| account.snapshot.as_ref())
        .or_else(|| {
            state
                .provider(selected_provider)
                .and_then(|provider| provider.legacy_display_snapshot.as_ref())
        });
    applet_bar_layout(
        snapshot.and_then(|snapshot| snapshot.applet_windows()),
        now,
        usage_amount_format,
    )
}

pub(super) fn applet_bar_layout(
    windows: Option<AppletWindows<'_>>,
    now: chrono::DateTime<chrono::Utc>,
    usage_amount_format: UsageAmountFormat,
) -> AppletBarLayout {
    let Some(windows) = windows else {
        return AppletBarLayout::empty_two_bar();
    };
    let primary =
        usage_display::displayed_amount_percent(windows.primary, now, usage_amount_format);
    match windows.secondary {
        Some(secondary) => AppletBarLayout::two_bar(
            primary,
            usage_display::displayed_amount_percent(secondary, now, usage_amount_format),
        ),
        None => AppletBarLayout::single_bar(primary),
    }
}

pub(super) fn select_provider(current: ProviderId, state: &AppState) -> ProviderId {
    if state
        .providers
        .iter()
        .any(|p| p.provider == current && p.enabled)
    {
        current
    } else {
        state
            .providers
            .iter()
            .find(|p| p.enabled)
            .map_or(ProviderId::Codex, |p| p.provider)
    }
}
