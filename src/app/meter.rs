// SPDX-License-Identifier: MPL-2.0

use cosmic::iced::widget::progress_bar;
use cosmic::iced::{Border, Color};

const HIGH_USED_PERCENT: f32 = 80.0;
const CRITICAL_USED_PERCENT: f32 = 95.0;
const MIN_GRAPHIC_CONTRAST: f32 = 3.0;
const OUTLINE_ALPHAS: [f32; 4] = [0.5, 0.65, 0.8, 1.0];
const OUTLINE_WIDTH: f32 = 1.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum UsageLevel {
    #[default]
    Normal,
    High,
    Critical,
}

impl UsageLevel {
    pub(super) fn from_used(used_percent: f32) -> Self {
        if used_percent >= CRITICAL_USED_PERCENT {
            Self::Critical
        } else if used_percent >= HIGH_USED_PERCENT {
            Self::High
        } else {
            Self::Normal
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct MeterSurface {
    pub surface: Color,
    pub foreground: Color,
}

impl MeterSurface {
    pub(super) fn panel(theme: &cosmic::Theme) -> Self {
        let background = theme.cosmic().background(theme.transparent);
        Self {
            surface: background.base.into(),
            foreground: background.on.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct MeterColors {
    pub fill: Color,
    pub outline: Color,
    surface: Color,
    foreground: Color,
}

impl MeterColors {
    pub(super) fn marker(&self, inside_fill: bool) -> Color {
        if !inside_fill {
            return self.foreground;
        }
        let surface_contrast = contrast_ratio(self.surface, opaque_over(self.fill, self.surface));
        let foreground_contrast =
            contrast_ratio(self.foreground, opaque_over(self.fill, self.surface));
        if surface_contrast >= foreground_contrast {
            self.surface
        } else {
            self.foreground
        }
    }
}

pub(super) fn meter_class(
    level: UsageLevel,
    surface: fn(&cosmic::Theme) -> MeterSurface,
) -> cosmic::theme::ProgressBar {
    cosmic::theme::ProgressBar::custom(move |theme| {
        let colors = theme_meter_colors(theme, level, surface(theme));
        progress_bar::Style {
            background: Color::TRANSPARENT.into(),
            bar: colors.fill.into(),
            border: Border {
                color: colors.outline,
                width: OUTLINE_WIDTH,
                radius: theme.cosmic().corner_radii.radius_xl.into(),
            },
        }
    })
}

pub(super) fn theme_meter_colors(
    theme: &cosmic::Theme,
    level: UsageLevel,
    meter_surface: MeterSurface,
) -> MeterColors {
    let cosmic = theme.cosmic();
    let preferred: Color = match level {
        UsageLevel::Normal => cosmic.accent.base,
        UsageLevel::High => cosmic.warning.base,
        UsageLevel::Critical => cosmic.destructive.base,
    }
    .into();
    meter_colors(
        preferred,
        MeterSurface {
            surface: opaque_over(
                meter_surface.surface,
                cosmic.background(theme.transparent).base.into(),
            ),
            ..meter_surface
        },
        cosmic.is_high_contrast,
    )
}

pub(super) fn meter_colors(
    preferred: Color,
    meter_surface: MeterSurface,
    high_contrast: bool,
) -> MeterColors {
    let MeterSurface {
        surface,
        foreground,
    } = meter_surface;
    let preferred_is_legible =
        contrast_ratio(opaque_over(preferred, surface), surface) >= MIN_GRAPHIC_CONTRAST;
    let fill = if preferred_is_legible && !high_contrast {
        preferred
    } else {
        foreground
    };
    MeterColors {
        fill,
        outline: meter_outline(foreground, surface),
        surface,
        foreground,
    }
}

fn meter_outline(foreground: Color, surface: Color) -> Color {
    OUTLINE_ALPHAS
        .into_iter()
        .map(|alpha| Color {
            a: foreground.a * alpha,
            ..foreground
        })
        .find(|outline| {
            contrast_ratio(opaque_over(*outline, surface), surface) >= MIN_GRAPHIC_CONTRAST
        })
        .unwrap_or(foreground)
}

pub(super) fn contrast_ratio(first: Color, second: Color) -> f32 {
    let first = relative_luminance(first);
    let second = relative_luminance(second);
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

fn relative_luminance(color: Color) -> f32 {
    0.2126 * linear_channel(color.r)
        + 0.7152 * linear_channel(color.g)
        + 0.0722 * linear_channel(color.b)
}

fn linear_channel(channel: f32) -> f32 {
    if channel <= 0.039_28 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn opaque_over(top: Color, bottom: Color) -> Color {
    let alpha = top.a.clamp(0.0, 1.0);
    let blend = |top: f32, bottom: f32| top * alpha + bottom * (1.0 - alpha);
    Color::from_rgb(
        blend(top.r, bottom.r),
        blend(top.g, bottom.g),
        blend(top.b, bottom.b),
    )
}

#[cfg(test)]
mod tests;
