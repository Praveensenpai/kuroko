//! `MTProto` admin and membership operations for Telegram channels and groups.

use super::space_types::{
    normalize_username, AdminRight, AdminRightsSpec, DeleteTarget, ResolvedSpace,
};
use anyhow::{bail, Context, Result};
use grammers_client::peer::Peer;
use grammers_client::{tl, Client};
use grammers_session::types::PeerRef;

#[derive(Debug, Clone)]
pub struct ResolvedUser {
    pub display: String,
    pub peer_ref: PeerRef,
}

/// Resolves a user or bot by `@username`, `https://t.me/<username>`, or dialog numeric ID.
pub async fn resolve_user(client: &Client, raw: &str) -> Result<ResolvedUser> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("User target cannot be empty");
    }
    if let Ok(uid) = trimmed.parse::<i64>() {
        if uid > 0 {
            return resolve_user_by_id(client, uid).await;
        }
    }

    let clean = normalize_username(trimmed)?;
    let peer = client
        .resolve_username(&clean)
        .await
        .with_context(|| format!("Failed to resolve @{clean}"))?
        .with_context(|| format!("@{clean} not found on Telegram"))?;

    if !matches!(peer, Peer::User(_)) {
        bail!("@{clean} is not a user or bot account");
    }

    let peer_ref = peer
        .to_ref()
        .await
        .map_err(|e| anyhow::anyhow!("Failed to convert @{clean} to PeerRef: {e}"))?
        .with_context(|| format!("@{clean} PeerRef missing"))?;

    Ok(ResolvedUser {
        display: format!("@{clean}"),
        peer_ref,
    })
}

async fn resolve_user_by_id(client: &Client, uid: i64) -> Result<ResolvedUser> {
    let mut dialogs = client.iter_dialogs();
    while let Some(dialog) = dialogs.next().await? {
        if let Peer::User(user) = dialog.peer() {
            if user.raw.id() == uid {
                let peer_ref = dialog
                    .peer()
                    .to_ref()
                    .await
                    .map_err(|e| anyhow::anyhow!("Failed to convert user {uid} to PeerRef: {e}"))?
                    .with_context(|| format!("User {uid} PeerRef missing"))?;
                let display = user
                    .username()
                    .map_or_else(|| uid.to_string(), |u| format!("@{u}"));
                return Ok(ResolvedUser { display, peer_ref });
            }
        }
    }
    bail!("User ID {uid} not found in dialogs. Pass @username instead.")
}

/// Sets or revokes administrator rights for `user` in `space`.
pub async fn set_space_admin(
    client: &Client,
    space: &ResolvedSpace,
    user: &ResolvedUser,
    rights: &AdminRightsSpec,
) -> Result<()> {
    let mut builder = client
        .set_admin_rights(space.peer_ref, user.peer_ref)
        .post_messages(rights.has(AdminRight::Post))
        .edit_messages(rights.has(AdminRight::Edit))
        .delete_messages(rights.has(AdminRight::Delete))
        .ban_users(rights.has(AdminRight::Ban))
        .invite_users(rights.has(AdminRight::Invite))
        .pin_messages(rights.has(AdminRight::Pin))
        .change_info(rights.has(AdminRight::ChangeInfo))
        .add_admins(rights.has(AdminRight::AddAdmins))
        .anonymous(rights.has(AdminRight::Anonymous))
        .manage_call(rights.has(AdminRight::ManageCall));

    if let Some(ref rank) = rights.rank {
        builder = builder.rank(rank.as_str());
    }

    builder.await.with_context(|| {
        format!(
            "Failed to update admin rights for {} in {} '{}'",
            user.display,
            space.info.kind.label(),
            space.info.title
        )
    })
}

/// Invites or adds one or more users/bots to a channel, supergroup, or basic group.
pub async fn add_space_members(
    client: &Client,
    space: &ResolvedSpace,
    users: &[ResolvedUser],
    fwd_limit: i32,
) -> Result<()> {
    if users.is_empty() {
        bail!("At least one user or bot must be specified");
    }
    match &space.target {
        DeleteTarget::Channel { .. } => {
            let input_users: Vec<tl::enums::InputUser> =
                users.iter().map(|u| u.peer_ref.into()).collect();
            let req = tl::functions::channels::InviteToChannel {
                channel: space.peer_ref.into(),
                users: input_users,
            };
            client.invoke(&req).await.with_context(|| {
                format!(
                    "Failed to add members to {} '{}'",
                    space.info.kind.label(),
                    space.info.title
                )
            })?;
        }
        DeleteTarget::BasicChat { id } => {
            for user in users {
                let req = tl::functions::messages::AddChatUser {
                    chat_id: *id,
                    user_id: user.peer_ref.into(),
                    fwd_limit,
                };
                client.invoke(&req).await.with_context(|| {
                    format!(
                        "Failed to add {} to basic group '{}'",
                        user.display, space.info.title
                    )
                })?;
            }
        }
    }
    Ok(())
}

/// Removes a user or bot from a channel, supergroup, or basic group.
pub async fn remove_space_member(
    client: &Client,
    space: &ResolvedSpace,
    user: &ResolvedUser,
) -> Result<()> {
    client
        .kick_participant(space.peer_ref, user.peer_ref)
        .await
        .with_context(|| {
            format!(
                "Failed to remove {} from {} '{}'",
                user.display,
                space.info.kind.label(),
                space.info.title
            )
        })
}
