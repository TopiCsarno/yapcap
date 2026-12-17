// SPDX-License-Identifier: MPL-2.0

use crate::config::host_user_home_dir;
use crate::providers::vibe::MISTRAL_API_KEY_ENV;
use std::fs;
use std::path::PathBuf;

pub(crate) const VIBE_HOME_ENV: &str = "VIBE_HOME";

pub(crate) fn discover_api_key() -> Option<String> {
    if let Some(key) = std::env::var(MISTRAL_API_KEY_ENV)
        .ok()
        .filter(|key| !key.is_empty())
    {
        return Some(key);
    }
    let dotenv_path = vibe_home()?.join(".env");
    let content = fs::read_to_string(dotenv_path).ok()?;
    parse_dotenv_key(&content, MISTRAL_API_KEY_ENV)
}

fn vibe_home() -> Option<PathBuf> {
    std::env::var_os(VIBE_HOME_ENV)
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| host_user_home_dir().map(|home| home.join(".vibe")))
}

pub(super) fn parse_dotenv_key(content: &str, target_key: &str) -> Option<String> {
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line
            .strip_prefix("export")
            .filter(|rest| rest.starts_with(char::is_whitespace))
            .map_or(line, str::trim_start);
        let Some((key, rest)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != target_key {
            continue;
        }
        if let Some(value) = parse_dotenv_value(rest.trim()).filter(|value| !value.is_empty()) {
            return Some(value);
        }
    }
    None
}

fn parse_dotenv_value(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    if let Some(quote) = bytes.first().copied().filter(|b| *b == b'"' || *b == b'\'') {
        let mut index = 1;
        let mut close = None;
        while index < bytes.len() {
            if bytes[index] == b'\\' && index + 1 < bytes.len() && bytes[index + 1] == quote {
                index += 2;
                continue;
            }
            if bytes[index] == quote {
                close = Some(index);
                break;
            }
            index += 1;
        }
        let close = close?;
        let trailing = raw[close + 1..].trim_start();
        if !trailing.is_empty() && !trailing.starts_with('#') {
            return None;
        }
        return Some(unescape_dotenv(&raw[1..close], quote == b'"'));
    }
    let comment_offset = bytes
        .windows(2)
        .position(|window| window[1] == b'#' && (window[0] as char).is_whitespace());
    let value = match comment_offset {
        Some(offset) => &raw[..offset],
        None => raw,
    };
    Some(value.trim_end().to_string())
}

fn unescape_dotenv(value: &str, double_quoted: bool) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let decoded = match chars.peek().copied() {
            Some('\\') => Some('\\'),
            Some('\'') => Some('\''),
            Some('"') if double_quoted => Some('"'),
            Some('a') if double_quoted => Some('\u{0007}'),
            Some('b') if double_quoted => Some('\u{0008}'),
            Some('f') if double_quoted => Some('\u{000c}'),
            Some('n') if double_quoted => Some('\n'),
            Some('r') if double_quoted => Some('\r'),
            Some('t') if double_quoted => Some('\t'),
            Some('v') if double_quoted => Some('\u{000b}'),
            _ => None,
        };
        if let Some(decoded) = decoded {
            chars.next();
            out.push(decoded);
        } else {
            out.push('\\');
        }
    }
    out
}
