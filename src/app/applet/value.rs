// SPDX-License-Identifier: MPL-2.0

use super::{applet_percent_cell_alignment, applet_percent_text};
use crate::app::{
    APPLET_PERCENT_CELL_HORIZONTAL_PAD, APPLET_PERCENT_GLYPH_WIDTH, Element, Length, Message,
    PanelValueDisplay, UsageAmountFormat, usage_display, widget,
};
use crate::currency_format;
use crate::model::UsageSnapshot;

pub(in crate::app) const APPLET_DEFAULT_FONT_SIZE: f32 = 13.0;
const PERCENT_WORST_CASE_CHARS: usize = 6;
const AMOUNT_WORST_CASE_CHARS: usize = 21;
const BOTH_SEPARATOR_CHARS: usize = 3;

pub(super) fn applet_worst_case_value_text(display: PanelValueDisplay) -> String {
    let n_chars = match display {
        PanelValueDisplay::Percent => PERCENT_WORST_CASE_CHARS,
        PanelValueDisplay::Amount => AMOUNT_WORST_CASE_CHARS,
        PanelValueDisplay::Both => {
            PERCENT_WORST_CASE_CHARS + BOTH_SEPARATOR_CHARS + AMOUNT_WORST_CASE_CHARS
        }
    };
    "0".repeat(n_chars)
}

pub(in crate::app) fn applet_value_cell_width_for_text(text: &str, font_size: f32) -> f32 {
    let n_chars = text.chars().count().max(4);
    let scale = font_size / APPLET_DEFAULT_FONT_SIZE;
    n_chars as f32 * APPLET_PERCENT_GLYPH_WIDTH * scale + APPLET_PERCENT_CELL_HORIZONTAL_PAD
}

pub(in crate::app) fn applet_value_text(
    snapshot: Option<&UsageSnapshot>,
    pinned_group: Option<&str>,
    now: chrono::DateTime<chrono::Utc>,
    usage_amount_format: UsageAmountFormat,
    panel_value_display: PanelValueDisplay,
) -> String {
    let displayed_percent = snapshot
        .and_then(|snapshot| snapshot.applet_windows_for_group(pinned_group))
        .map(|windows| {
            usage_display::displayed_amount_percent(windows.primary, now, usage_amount_format)
        })
        .unwrap_or(0.0);
    let percent = applet_percent_text(displayed_percent);
    let amount = snapshot
        .and_then(|snapshot| snapshot.provider_cost.as_ref())
        .map(|cost| match usage_amount_format {
            UsageAmountFormat::Used => currency_format::format_panel_amount(cost),
            UsageAmountFormat::Left => currency_format::format_panel_amount_remaining(cost),
        });
    match panel_value_display {
        PanelValueDisplay::Percent => percent,
        PanelValueDisplay::Amount => amount.unwrap_or(percent),
        PanelValueDisplay::Both => match amount {
            Some(amount) => format!("{percent} · {amount}"),
            None => percent,
        },
    }
}

pub(super) fn applet_value_cell(text: String, font_size: f32) -> Element<'static, Message> {
    let width = applet_value_cell_width_for_text(&text, font_size);
    widget::container(widget::text(text).size(font_size))
        .width(Length::Fixed(width))
        .align_x(applet_percent_cell_alignment())
        .into()
}
