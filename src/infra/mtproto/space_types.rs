//! Domain-like value types and pure ID/username helpers for `MTProto` spaces.

use anyhow::{bail, Result};
use grammers_session::types::PeerRef;
use serde::Serialize;
use std::collections::BTreeSet;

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
    pub peer_ref: PeerRef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AdminRight {
    Post,
    Edit,
    Delete,
    Ban,
    Invite,
    Pin,
    ChangeInfo,
    AddAdmins,
    Anonymous,
    ManageCall,
}

impl AdminRight {
    /// Returns the human-readable permission key.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Post => "post_messages",
            Self::Edit => "edit_messages",
            Self::Delete => "delete_messages",
            Self::Ban => "ban_users",
            Self::Invite => "invite_users",
            Self::Pin => "pin_messages",
            Self::ChangeInfo => "change_info",
            Self::AddAdmins => "add_admins",
            Self::Anonymous => "anonymous",
            Self::ManageCall => "manage_call",
        }
    }

    /// Returns all standard administrator permissions (excluding anonymous).
    #[must_use]
    pub const fn all_standard() -> &'static [Self] {
        &[
            Self::Post,
            Self::Edit,
            Self::Delete,
            Self::Ban,
            Self::Invite,
            Self::Pin,
            Self::ChangeInfo,
            Self::AddAdmins,
            Self::ManageCall,
        ]
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AdminRightsSpec {
    pub rights: BTreeSet<AdminRight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<String>,
}

impl AdminRightsSpec {
    /// Returns true if the given permission is enabled.
    #[must_use]
    pub fn has(&self, right: AdminRight) -> bool {
        self.rights.contains(&right)
    }

    /// Returns a list of enabled permission names for display and JSON output.
    #[must_use]
    pub fn enabled_names(&self) -> Vec<&'static str> {
        self.rights.iter().map(|r| r.label()).collect()
    }
}

/// Normalizes a `@username` or `https://t.me/<username>` input without leading `@`.
pub fn normalize_username(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if let Some(tme_user) = extract_tme_username(trimmed) {
        return Ok(tme_user.to_string());
    }
    let clean = trimmed.trim_start_matches('@').to_string();
    if clean.is_empty() {
        bail!("Username cannot be empty");
    }
    Ok(clean)
}

/// Extracts an invite hash from `https://t.me/+<hash>` or `t.me/joinchat/<hash>`.
#[must_use]
pub fn extract_invite_hash(raw: &str) -> Option<&str> {
    let path = strip_tme_prefix(raw)?;
    let path = path
        .split(['?', '#'])
        .next()
        .unwrap_or(path)
        .trim_matches('/');
    if let Some(hash) = path.strip_prefix('+') {
        return (!hash.is_empty() && !hash.contains('/')).then_some(hash);
    }
    if let Some(hash) = path.strip_prefix("joinchat/") {
        return (!hash.is_empty() && !hash.contains('/')).then_some(hash);
    }
    None
}

/// Extracts a username from `https://t.me/<username>` (excluding invite links).
#[must_use]
pub fn extract_tme_username(raw: &str) -> Option<&str> {
    if extract_invite_hash(raw).is_some() {
        return None;
    }
    let path = strip_tme_prefix(raw)?;
    let clean = path
        .split(['?', '#'])
        .next()
        .unwrap_or(path)
        .trim_matches('/');
    if clean.is_empty() || clean.contains('/') || clean.starts_with('+') {
        return None;
    }
    Some(clean)
}

fn strip_tme_prefix(raw: &str) -> Option<&str> {
    let trimmed = raw.trim();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);
    without_scheme
        .strip_prefix("t.me/")
        .or_else(|| without_scheme.strip_prefix("telegram.me/"))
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
            normalize_username("https://t.me/my_chan").ok(),
            Some("my_chan".into())
        );
        assert!(normalize_username("@").is_err());
        assert!(normalize_username("   ").is_err());
    }

    #[test]
    fn test_extract_invite_hash() {
        assert_eq!(
            extract_invite_hash("https://t.me/+MTuTsr5CT9c3YWNl"),
            Some("MTuTsr5CT9c3YWNl")
        );
        assert_eq!(
            extract_invite_hash("t.me/joinchat/AbCdEf123"),
            Some("AbCdEf123")
        );
        assert_eq!(extract_invite_hash("https://t.me/public_chan"), None);
    }

    #[test]
    fn test_extract_tme_username() {
        assert_eq!(
            extract_tme_username("https://t.me/public_chan?start=1"),
            Some("public_chan")
        );
        assert_eq!(extract_tme_username("https://t.me/+AbcDef"), None);
    }

    #[test]
    fn test_parse_target_id() {
        assert_eq!(parse_target_id("123456"), Some(123_456));
        assert_eq!(parse_target_id("-100123456"), Some(123_456));
        assert_eq!(parse_target_id("-98765"), Some(98_765));
        assert_eq!(parse_target_id("@username"), None);
    }

    #[test]
    fn test_to_bot_api_id() {
        assert_eq!(
            to_bot_api_id(1_234_567_890, SpaceKind::Channel),
            -1_001_234_567_890
        );
        assert_eq!(to_bot_api_id(98_765, SpaceKind::BasicGroup), -98_765);
    }
}
