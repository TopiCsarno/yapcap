// SPDX-License-Identifier: MPL-2.0

use crate::config::ProviderIconStyle;
use crate::model::ProviderId;
use cosmic::widget::icon::{self, Handle};

pub fn provider_icon_handle(provider: ProviderId, style: ProviderIconStyle) -> Handle {
    match (style, color_icon(provider)) {
        (ProviderIconStyle::Color, Some(bytes)) => icon::from_svg_bytes(bytes),
        _ => icon::from_svg_bytes(mono_icon(provider)).symbolic(true),
    }
}

pub fn app_icon_handle() -> Handle {
    icon::from_svg_bytes(include_bytes!("../../resources/tanken.svg"))
}

fn color_icon(provider: ProviderId) -> Option<&'static [u8]> {
    let bytes: &'static [u8] = match provider {
        ProviderId::Codex => include_bytes!("../../resources/providers/codex-color.svg"),
        ProviderId::Claude => include_bytes!("../../resources/providers/claude-color.svg"),
        ProviderId::Gemini => include_bytes!("../../resources/providers/gemini-color.svg"),
        ProviderId::Antigravity => {
            include_bytes!("../../resources/providers/antigravity-color.svg")
        }
        ProviderId::Copilot => include_bytes!("../../resources/providers/copilot-color.svg"),
        ProviderId::Minimax => include_bytes!("../../resources/providers/minimax-color.svg"),
        ProviderId::Kimi => include_bytes!("../../resources/providers/kimi-color.svg"),
        ProviderId::Cursor
        | ProviderId::Zai
        | ProviderId::Synthetic
        | ProviderId::OpenCodeGo
        | ProviderId::CommandCode
        | ProviderId::Grok
        | ProviderId::OpenRouter => return None,
    };
    Some(bytes)
}

fn mono_icon(provider: ProviderId) -> &'static [u8] {
    match provider {
        ProviderId::Codex => include_bytes!("../../resources/providers/codex.svg"),
        ProviderId::Claude => include_bytes!("../../resources/providers/claude.svg"),
        ProviderId::Cursor => include_bytes!("../../resources/providers/cursor.svg"),
        ProviderId::Gemini => include_bytes!("../../resources/providers/gemini.svg"),
        ProviderId::Antigravity => include_bytes!("../../resources/providers/antigravity.svg"),
        ProviderId::Copilot => include_bytes!("../../resources/providers/copilot.svg"),
        ProviderId::Minimax => include_bytes!("../../resources/providers/minimax.svg"),
        ProviderId::Zai => include_bytes!("../../resources/providers/zai.svg"),
        ProviderId::Kimi => include_bytes!("../../resources/providers/kimi.svg"),
        ProviderId::Synthetic => include_bytes!("../../resources/providers/synthetic.svg"),
        ProviderId::OpenCodeGo => include_bytes!("../../resources/providers/opencode-go.svg"),
        ProviderId::CommandCode => include_bytes!("../../resources/providers/command-code.svg"),
        ProviderId::Grok => include_bytes!("../../resources/providers/grok.svg"),
        ProviderId::OpenRouter => include_bytes!("../../resources/providers/openrouter.svg"),
    }
}

#[cfg(test)]
mod tests {
    use super::{color_icon, provider_icon_handle};
    use crate::config::ProviderIconStyle;
    use crate::model::ProviderId;

    #[test]
    fn monochrome_icons_are_symbolic_for_every_provider() {
        for provider in ProviderId::ALL {
            assert!(provider_icon_handle(provider, ProviderIconStyle::Monochrome).symbolic);
        }
    }

    #[test]
    fn color_style_uses_brand_art_and_keeps_mono_brands_symbolic() {
        for provider in ProviderId::ALL {
            let handle = provider_icon_handle(provider, ProviderIconStyle::Color);
            assert_eq!(
                handle.symbolic,
                color_icon(provider).is_none(),
                "{provider:?}"
            );
        }
        assert!(color_icon(ProviderId::Codex).is_some());
        assert!(color_icon(ProviderId::Zai).is_none());
    }
}
