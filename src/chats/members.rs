//! CLI handlers for `add` and `remove` member subcommands on channels and groups.

use crate::cli::{SpaceAddArgs, SpaceRemoveArgs};
use crate::infra::mtproto::{
    add_space_members, connect_authorized, normalize_username, remove_space_member, resolve_space,
    resolve_user,
};
use anyhow::{bail, Result};
use colored::Colorize;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct MemberDryRun<'a> {
    dry_run: bool,
    action: &'a str,
    kind: &'a str,
    target: &'a str,
    users: Vec<String>,
}

#[derive(Debug, Serialize)]
struct MemberOutcome<'a> {
    action: &'a str,
    id: i64,
    bot_api_id: i64,
    kind: &'a str,
    title: &'a str,
    users: Vec<String>,
}

/// Adds one or more users or bots to a channel or group.
pub async fn handle_add(args: SpaceAddArgs, want_group: bool) -> Result<()> {
    let kind_label = if want_group { "group" } else { "channel" };
    if args.dry_run {
        return print_add_dry_run(&args, kind_label);
    }

    let engine = connect_authorized().await?;
    let client = engine.client();
    let space = resolve_space(client, &args.target, want_group).await?;

    let mut resolved_users = Vec::with_capacity(args.users.len());
    for raw in &args.users {
        resolved_users.push(resolve_user(client, raw).await?);
    }

    add_space_members(client, &space, &resolved_users, args.fwd_limit).await?;
    let labels: Vec<String> = resolved_users.iter().map(|u| u.display.clone()).collect();

    if args.json {
        let out = MemberOutcome {
            action: "add",
            id: space.info.id,
            bot_api_id: space.info.bot_api_id,
            kind: space.info.kind.label(),
            title: &space.info.title,
            users: labels,
        };
        println!("{}", serde_json::to_string_pretty(&out)?);
        return Ok(());
    }

    println!(
        "  {} Added [{}] to {} '{}'",
        "✔".green().bold(),
        labels.join(", ").cyan(),
        space.info.kind.label(),
        space.info.title.cyan()
    );
    Ok(())
}

/// Removes a user or bot from a channel or group.
pub async fn handle_remove(args: SpaceRemoveArgs, want_group: bool) -> Result<()> {
    let kind_label = if want_group { "group" } else { "channel" };
    if args.dry_run {
        return print_remove_dry_run(&args, kind_label);
    }
    if !args.yes {
        bail!(
            "Refusing to remove '{}' from {kind_label} '{}' without --yes. Re-run with --yes to confirm or --dry-run to preview.",
            args.user,
            args.target
        );
    }

    let engine = connect_authorized().await?;
    let client = engine.client();
    let space = resolve_space(client, &args.target, want_group).await?;
    let user = resolve_user(client, &args.user).await?;
    remove_space_member(client, &space, &user).await?;

    if args.json {
        let out = MemberOutcome {
            action: "remove",
            id: space.info.id,
            bot_api_id: space.info.bot_api_id,
            kind: space.info.kind.label(),
            title: &space.info.title,
            users: vec![user.display],
        };
        println!("{}", serde_json::to_string_pretty(&out)?);
        return Ok(());
    }

    println!(
        "  {} Removed {} from {} '{}'",
        "✔".green().bold(),
        user.display.cyan(),
        space.info.kind.label(),
        space.info.title.cyan()
    );
    Ok(())
}

/// Normalizes a user display string for offline dry-run previews.
pub(crate) fn format_user_label(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        bail!("User target cannot be empty");
    }
    if let Ok(uid) = trimmed.parse::<i64>() {
        if uid > 0 {
            return Ok(uid.to_string());
        }
    }
    Ok(format!("@{}", normalize_username(trimmed)?))
}

fn print_add_dry_run(args: &SpaceAddArgs, kind_label: &str) -> Result<()> {
    if args.target.trim().is_empty() {
        bail!("Target cannot be empty");
    }
    let users = args
        .users
        .iter()
        .map(|u| format_user_label(u))
        .collect::<Result<Vec<_>>>()?;

    if args.json {
        let preview = MemberDryRun {
            dry_run: true,
            action: "add",
            kind: kind_label,
            target: args.target.trim(),
            users,
        };
        println!("{}", serde_json::to_string_pretty(&preview)?);
        return Ok(());
    }
    println!(
        "[dry-run] Would add [{}] to {kind_label} '{}'",
        users.join(", "),
        args.target.trim()
    );
    Ok(())
}

fn print_remove_dry_run(args: &SpaceRemoveArgs, kind_label: &str) -> Result<()> {
    if args.target.trim().is_empty() {
        bail!("Target cannot be empty");
    }
    let user = format_user_label(&args.user)?;
    if args.json {
        let preview = MemberDryRun {
            dry_run: true,
            action: "remove",
            kind: kind_label,
            target: args.target.trim(),
            users: vec![user],
        };
        println!("{}", serde_json::to_string_pretty(&preview)?);
        return Ok(());
    }
    println!(
        "[dry-run] Would remove {user} from {kind_label} '{}'",
        args.target.trim()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_user_label() {
        assert_eq!(format_user_label("@alice").ok(), Some("@alice".into()));
        assert_eq!(
            format_user_label("https://t.me/my_bot").ok(),
            Some("@my_bot".into())
        );
        assert_eq!(format_user_label("123456").ok(), Some("123456".into()));
        assert!(format_user_label("   ").is_err());
    }
}
