//! Domain-like value types and pure ID/username helpers for `MTProto` spaces.

use anyhow::{bail, Result};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SpaceKind {
    Channel,
    Supergroup,
    BasicGroup,
}

impl SpaceKind {
    /// Returns a human-readable label for this space kind.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Channel => "channel",
            Self::Supergroup => "supergroup",
            Self::BasicGroup => "basic_group",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SpaceInfo {
    pub id: i64,
    pub bot_api_id: i64,
    pub kind: SpaceKind,
    pub title: String,
    pub username: Option<String>,
    pub visibility: String,
    pub creator: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite_link: Option<String>,
}

pub struct CreateSpaceParams<'a> {
    pub title: &'a str,
    pub about: &'a str,
    pub public_username: Option<&'a str>,
    pub is_group: bool,
}

#[derive(Debug, Clone)]
pub enum DeleteTarget {
    Channel { id: i64, access_hash: i64 },
    BasicChat { id: i64 },
}

#[derive(Debug, Clone)]
pub struct ResolvedSpace {
    pub info: SpaceInfo,
    pub target: DeleteTarget,
}

/// Normalizes a `@username` input by trimming whitespace and a leading `@`.
pub fn normalize_username(raw: &str) -> Result<String> {
    let clean = raw.trim().trim_start_matches('@').to_string();
    if clean.is_empty() {
        bail!("Username cannot be empty");
    }
    Ok(clean)
}

/// Parses a bare positive ID or Bot API chat ID (`-100...` or `-...`) into its bare ID.
#[must_use]
pub fn parse_target_id(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("-100") {
        return rest.parse::<i64>().ok().filter(|id| *id > 0);
    }
    if let Some(rest) = trimmed.strip_prefix('-') {
        return rest.parse::<i64>().ok().filter(|id| *id > 0);
    }
    trimmed.parse::<i64>().ok().filter(|id| *id > 0)
}

/// Computes the Telegram Bot API chat ID from a bare ID and kind.
#[must_use]
pub const fn to_bot_api_id(bare_id: i64, kind: SpaceKind) -> i64 {
    match kind {
        SpaceKind::Channel | SpaceKind::Supergroup => -1_000_000_000_000 - bare_id,
        SpaceKind::BasicGroup => -bare_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_username() {
        assert_eq!(normalize_username("@my_chan").ok(), Some("my_chan".into()));
        assert_eq!(
            normalize_username("  my_chan ").ok(),
            Some("my_chan".into())
        );
        assert!(normalize_username("@").is_err());
        assert!(normalize_username("   ").is_err());
    }

    #[test]
    fn test_parse_target_id() {
        assert_eq!(parse_target_id("123456"), Some(123_456));
        assert_eq!(parse_target_id("-100123456"), Some(123_456));
        assert_eq!(parse_target_id("-98765"), Some(98_765));
        assert_eq!(parse_target_id("@username"), None);
        assert_eq!(parse_target_id("My Channel"), None);
    }

    #[test]
    fn test_to_bot_api_id() {
        assert_eq!(
            to_bot_api_id(1_234_567_890, SpaceKind::Channel),
            -1_001_234_567_890
        );
        assert_eq!(
            to_bot_api_id(1_234_567_890, SpaceKind::Supergroup),
            -1_001_234_567_890
        );
        assert_eq!(to_bot_api_id(98_765, SpaceKind::BasicGroup), -98_765);
    }
}
