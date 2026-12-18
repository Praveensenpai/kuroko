//! `MTProto` operations for creating, listing, and deleting Telegram channels and groups.

use super::space_types::{
    extract_invite_hash, extract_tme_username, normalize_username, parse_target_id, to_bot_api_id,
    CreateSpaceParams, DeleteTarget, ResolvedSpace, SpaceInfo, SpaceKind,
};
use anyhow::{bail, Context, Result};
use grammers_client::peer::Peer;
use grammers_client::{tl, Client};
use grammers_session::types::PeerRef;

/// Creates a new broadcast channel or supergroup (private by default, or public with username).
pub async fn create_space(client: &Client, params: CreateSpaceParams<'_>) -> Result<SpaceInfo> {
    let title = params.title.trim();
    if title.is_empty() {
        bail!("Title cannot be empty");
    }
    let clean_username = params.public_username.map(normalize_username).transpose()?;

    let req = tl::functions::channels::CreateChannel {
        broadcast: !params.is_group,
        megagroup: params.is_group,
        for_import: false,
        forum: false,
        title: title.to_string(),
        about: params.about.trim().to_string(),
        geo_point: None,
        address: None,
        ttl_period: None,
    };

    let updates = client
        .invoke(&req)
        .await
        .context("Failed to create Telegram channel/supergroup")?;
    let ch = extract_created_channel(updates)?;
    let access_hash = ch.access_hash.unwrap_or(0);

    if let Some(ref username) = clean_username {
        assign_public_username(client, ch.id, access_hash, username).await?;
    }
    let invite_link = if clean_username.is_none() {
        export_channel_invite(client, ch.id, access_hash).await
    } else {
        None
    };

    let kind = if params.is_group {
        SpaceKind::Supergroup
    } else {
        SpaceKind::Channel
    };
    Ok(build_created_info(ch, kind, clean_username, invite_link))
}

async fn assign_public_username(
    client: &Client,
    channel_id: i64,
    access_hash: i64,
    username: &str,
) -> Result<()> {
    let input_channel = tl::enums::InputChannel::Channel(tl::types::InputChannel {
        channel_id,
        access_hash,
    });
    let set_req = tl::functions::channels::UpdateUsername {
        channel: input_channel.clone(),
        username: username.to_string(),
    };
    if let Err(err) = client.invoke(&set_req).await {
        let cleanup = tl::functions::channels::DeleteChannel {
            channel: input_channel,
        };
        let _ = client.invoke(&cleanup).await;
        return Err(err).with_context(|| format!("Failed to assign public username @{username}"));
    }
    Ok(())
}

fn build_created_info(
    ch: tl::types::Channel,
    kind: SpaceKind,
    username: Option<String>,
    invite_link: Option<String>,
) -> SpaceInfo {
    let visibility = if username.is_some() {
        "public"
    } else {
        "private"
    };
    SpaceInfo {
        id: ch.id,
        bot_api_id: to_bot_api_id(ch.id, kind),
        kind,
        title: ch.title,
        username,
        visibility: visibility.to_string(),
        creator: ch.creator,
        invite_link,
    }
}

/// Lists channels or groups in the logged-in user's dialog list.
pub async fn list_spaces(client: &Client, want_group: bool) -> Result<Vec<SpaceInfo>> {
    let mut out = Vec::new();
    let mut dialogs = client.iter_dialogs();
    while let Some(dialog) = dialogs.next().await? {
        if let Some(resolved) = peer_to_resolved(dialog.peer(), want_group).await? {
            out.push(resolved.info);
        }
    }
    Ok(out)
}

/// Resolves a channel or group by invite link, `@username`, `t.me/<user>`, ID, or exact title.
pub async fn resolve_space(
    client: &Client,
    target: &str,
    want_group: bool,
) -> Result<ResolvedSpace> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        bail!("Target cannot be empty");
    }

    if let Some(hash) = extract_invite_hash(trimmed) {
        return resolve_by_invite_hash(client, hash, want_group).await;
    }

    if let Some(found) = find_in_dialogs(client, trimmed, want_group).await? {
        return Ok(found);
    }

    let username = trimmed
        .strip_prefix('@')
        .or_else(|| extract_tme_username(trimmed));
    if let Some(uname) = username {
        if let Some(peer) = client.resolve_username(uname).await? {
            if let Some(resolved) = peer_to_resolved(&peer, want_group).await? {
                return Ok(resolved);
            }
            let expected = if want_group { "group" } else { "channel" };
            bail!("@{uname} exists on Telegram, but it is not a {expected}");
        }
    }

    let kind_label = if want_group { "group" } else { "channel" };
    bail!("No {kind_label} found matching '{trimmed}'")
}

async fn resolve_by_invite_hash(
    client: &Client,
    hash: &str,
    want_group: bool,
) -> Result<ResolvedSpace> {
    let req = tl::functions::messages::CheckChatInvite {
        hash: hash.to_string(),
    };
    let invite = client
        .invoke(&req)
        .await
        .with_context(|| format!("Failed to check invite link +{hash}"))?;

    let chat = match invite {
        tl::enums::ChatInvite::Already(c) => c.chat,
        tl::enums::ChatInvite::Peek(c) => c.chat,
        tl::enums::ChatInvite::Invite(info) => {
            bail!(
                "You are not a member of '{}' yet. Join it in Telegram before running this command.",
                info.title
            );
        }
    };

    let peer = Peer::from_raw(client, chat);
    if let Some(resolved) = peer_to_resolved(&peer, want_group).await? {
        return Ok(resolved);
    }
    let expected = if want_group { "group" } else { "channel" };
    bail!("Invite link +{hash} does not point to a {expected}")
}

async fn find_in_dialogs(
    client: &Client,
    trimmed: &str,
    want_group: bool,
) -> Result<Option<ResolvedSpace>> {
    let target_id = parse_target_id(trimmed);
    let clean_user = trimmed
        .strip_prefix('@')
        .or_else(|| extract_tme_username(trimmed));
    let mut title_matches = Vec::new();
    let mut dialogs = client.iter_dialogs();

    while let Some(dialog) = dialogs.next().await? {
        let Some(resolved) = peer_to_resolved(dialog.peer(), want_group).await? else {
            continue;
        };
        if matches_dialog(&resolved, target_id, clean_user, trimmed) {
            if resolved.info.title == trimmed && target_id.is_none() && clean_user.is_none() {
                title_matches.push(resolved);
            } else {
                return Ok(Some(resolved));
            }
        }
    }

    if title_matches.len() > 1 {
        let ids: Vec<String> = title_matches
            .iter()
            .map(|m| m.info.id.to_string())
            .collect();
        bail!(
            "Multiple items match title '{trimmed}' (IDs: {}). Specify ID or @username instead.",
            ids.join(", ")
        );
    }
    Ok(title_matches.into_iter().next())
}

fn matches_dialog(
    resolved: &ResolvedSpace,
    target_id: Option<i64>,
    clean_user: Option<&str>,
    trimmed: &str,
) -> bool {
    if target_id == Some(resolved.info.id) {
        return true;
    }
    if let Some(uname) = clean_user {
        if resolved
            .info
            .username
            .as_deref()
            .is_some_and(|u| u.eq_ignore_ascii_case(uname))
        {
            return true;
        }
    }
    resolved.info.title == trimmed
}

/// Deletes a resolved channel, supergroup, or basic group.
pub async fn delete_space(client: &Client, space: &ResolvedSpace) -> Result<()> {
    match &space.target {
        DeleteTarget::Channel { id, access_hash } => {
            let req = tl::functions::channels::DeleteChannel {
                channel: tl::enums::InputChannel::Channel(tl::types::InputChannel {
                    channel_id: *id,
                    access_hash: *access_hash,
                }),
            };
            client.invoke(&req).await.with_context(|| {
                format!(
                    "Failed to delete {} '{}'",
                    space.info.kind.label(),
                    space.info.title
                )
            })?;
        }
        DeleteTarget::BasicChat { id } => {
            let req = tl::functions::messages::DeleteChat { chat_id: *id };
            client
                .invoke(&req)
                .await
                .with_context(|| format!("Failed to delete basic group '{}'", space.info.title))?;
        }
    }
    Ok(())
}

fn extract_created_channel(updates: tl::enums::Updates) -> Result<tl::types::Channel> {
    let chats = match updates {
        tl::enums::Updates::Updates(u) => u.chats,
        tl::enums::Updates::Combined(u) => u.chats,
        other => bail!("Unexpected response from CreateChannel: {other:?}"),
    };

    for chat in chats {
        if let tl::enums::Chat::Channel(ch) = chat {
            return Ok(ch);
        }
    }
    bail!("Telegram created the space, but no channel metadata was returned")
}

async fn export_channel_invite(
    client: &Client,
    channel_id: i64,
    access_hash: i64,
) -> Option<String> {
    let req = tl::functions::messages::ExportChatInvite {
        legacy_revoke_permanent: false,
        request_needed: false,
        peer: tl::enums::InputPeer::Channel(tl::types::InputPeerChannel {
            channel_id,
            access_hash,
        }),
        expire_date: None,
        usage_limit: None,
        title: None,
        subscription_pricing: None,
    };
    let Ok(tl::enums::ExportedChatInvite::ChatInviteExported(invite)) = client.invoke(&req).await
    else {
        return None;
    };
    Some(invite.link)
}

async fn peer_to_resolved(peer: &Peer, want_group: bool) -> Result<Option<ResolvedSpace>> {
    let peer_ref = peer
        .to_ref()
        .await
        .map_err(|e| anyhow::anyhow!("Failed to convert peer to PeerRef: {e}"))?;
    let Some(peer_ref) = peer_ref else {
        return Ok(None);
    };
    Ok(match peer {
        Peer::Channel(ch) if !want_group => {
            Some(channel_to_resolved(&ch.raw, SpaceKind::Channel, peer_ref))
        }
        Peer::Group(gr) if want_group => group_to_resolved(&gr.raw, peer_ref),
        _ => None,
    })
}

fn channel_to_resolved(
    ch: &tl::types::Channel,
    kind: SpaceKind,
    peer_ref: PeerRef,
) -> ResolvedSpace {
    let username = ch.username.clone();
    let visibility = if username.is_some() {
        "public"
    } else {
        "private"
    };
    ResolvedSpace {
        info: SpaceInfo {
            id: ch.id,
            bot_api_id: to_bot_api_id(ch.id, kind),
            kind,
            title: ch.title.clone(),
            username,
            visibility: visibility.to_string(),
            creator: ch.creator,
            invite_link: None,
        },
        target: DeleteTarget::Channel {
            id: ch.id,
            access_hash: ch.access_hash.unwrap_or(0),
        },
        peer_ref,
    }
}

fn group_to_resolved(raw: &tl::enums::Chat, peer_ref: PeerRef) -> Option<ResolvedSpace> {
    match raw {
        tl::enums::Chat::Channel(ch) if !ch.broadcast => {
            Some(channel_to_resolved(ch, SpaceKind::Supergroup, peer_ref))
        }
        tl::enums::Chat::Chat(ch) => Some(ResolvedSpace {
            info: SpaceInfo {
                id: ch.id,
                bot_api_id: to_bot_api_id(ch.id, SpaceKind::BasicGroup),
                kind: SpaceKind::BasicGroup,
                title: ch.title.clone(),
                username: None,
                visibility: "private".to_string(),
                creator: ch.creator,
                invite_link: None,
            },
            target: DeleteTarget::BasicChat { id: ch.id },
            peer_ref,
        }),
        _ => None,
    }
}
