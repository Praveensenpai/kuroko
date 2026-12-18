//! CLI handlers for `promote` and `demote` subcommands on channels and groups.

use super::members::format_user_label;
use crate::cli::{SpaceDemoteArgs, SpacePromoteArgs};
use crate::infra::mtproto::{
    connect_authorized, resolve_space, resolve_user, set_space_admin, AdminRight, AdminRightsSpec,
};
use anyhow::{bail, Result};
use colored::Colorize;
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Serialize)]
struct AdminDryRun<'a> {
    dry_run: bool,
    action: &'a str,
    kind: &'a str,
    target: &'a str,
    user: String,
    rights: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rank: Option<&'a str>,
}

#[derive(Debug, Serialize)]
struct AdminOutcome<'a> {
    action: &'a str,
    id: i64,
    bot_api_id: i64,
    kind: &'a str,
    title: &'a str,
    user: &'a str,
    rights: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rank: Option<&'a str>,
}

/// Promotes a user or bot to administrator in a channel or group.
pub async fn handle_promote(args: SpacePromoteArgs, want_group: bool) -> Result<()> {
    let spec = build_rights_spec(&args, want_group);
    let kind_label = if want_group { "group" } else { "channel" };

    if args.dry_run {
        return print_promote_dry_run(&args, &spec, kind_label);
    }

    let engine = connect_authorized().await?;
    let client = engine.client();
    let space = resolve_space(client, &args.target, want_group).await?;
    let user = resolve_user(client, &args.user).await?;
    set_space_admin(client, &space, &user, &spec).await?;

    if args.json {
        let out = AdminOutcome {
            action: "promote",
            id: space.info.id,
            bot_api_id: space.info.bot_api_id,
            kind: space.info.kind.label(),
            title: &space.info.title,
            user: &user.display,
            rights: spec.enabled_names(),
            rank: spec.rank.as_deref(),
        };
        println!("{}", serde_json::to_string_pretty(&out)?);
        return Ok(());
    }

    println!(
        "  {} Promoted {} in {} '{}' ({})",
        "✔".green().bold(),
        user.display.cyan(),
        space.info.kind.label(),
        space.info.title.cyan(),
        spec.enabled_names().join(", ")
    );
    Ok(())
}

/// Revokes administrator rights from a user or bot in a channel or group.
pub async fn handle_demote(args: SpaceDemoteArgs, want_group: bool) -> Result<()> {
    let kind_label = if want_group { "group" } else { "channel" };
    if args.dry_run {
        return print_demote_dry_run(&args, kind_label);
    }
    if !args.yes {
        bail!(
            "Refusing to demote '{}' in {kind_label} '{}' without --yes. Re-run with --yes to confirm or --dry-run to preview.",
            args.user,
            args.target
        );
    }

    let engine = connect_authorized().await?;
    let client = engine.client();
    let space = resolve_space(client, &args.target, want_group).await?;
    let user = resolve_user(client, &args.user).await?;
    let empty = AdminRightsSpec::default();
    set_space_admin(client, &space, &user, &empty).await?;

    if args.json {
        let out = AdminOutcome {
            action: "demote",
            id: space.info.id,
            bot_api_id: space.info.bot_api_id,
            kind: space.info.kind.label(),
            title: &space.info.title,
            user: &user.display,
            rights: Vec::new(),
            rank: None,
        };
        println!("{}", serde_json::to_string_pretty(&out)?);
        return Ok(());
    }

    println!(
        "  {} Demoted {} in {} '{}'",
        "✔".green().bold(),
        user.display.cyan(),
        space.info.kind.label(),
        space.info.title.cyan()
    );
    Ok(())
}

fn build_rights_spec(args: &SpacePromoteArgs, want_group: bool) -> AdminRightsSpec {
    let mut rights = BTreeSet::new();
    if args.all {
        rights.extend(AdminRight::all_standard().iter().copied());
    }
    for r in &args.rights {
        rights.insert((*r).into());
    }
    if rights.is_empty() {
        if want_group {
            rights.extend([AdminRight::Delete, AdminRight::Invite, AdminRight::Pin]);
        } else {
            rights.insert(AdminRight::Post);
        }
    }
    let rank = args
        .rank
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    AdminRightsSpec { rights, rank }
}

fn print_promote_dry_run(
    args: &SpacePromoteArgs,
    spec: &AdminRightsSpec,
    kind_label: &str,
) -> Result<()> {
    if args.target.trim().is_empty() {
        bail!("Target cannot be empty");
    }
    let user = format_user_label(&args.user)?;
    if args.json {
        let preview = AdminDryRun {
            dry_run: true,
            action: "promote",
            kind: kind_label,
            target: args.target.trim(),
            user,
            rights: spec.enabled_names(),
            rank: spec.rank.as_deref(),
        };
        println!("{}", serde_json::to_string_pretty(&preview)?);
        return Ok(());
    }
    println!(
        "[dry-run] Would promote {user} in {kind_label} '{}' with [{}]",
        args.target.trim(),
        spec.enabled_names().join(", ")
    );
    Ok(())
}

fn print_demote_dry_run(args: &SpaceDemoteArgs, kind_label: &str) -> Result<()> {
    if args.target.trim().is_empty() {
        bail!("Target cannot be empty");
    }
    let user = format_user_label(&args.user)?;
    if args.json {
        let preview = AdminDryRun {
            dry_run: true,
            action: "demote",
            kind: kind_label,
            target: args.target.trim(),
            user,
            rights: Vec::new(),
            rank: None,
        };
        println!("{}", serde_json::to_string_pretty(&preview)?);
        return Ok(());
    }
    println!(
        "[dry-run] Would demote {user} in {kind_label} '{}'",
        args.target.trim()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::CliAdminRight;

    fn base_args() -> SpacePromoteArgs {
        SpacePromoteArgs {
            target: "chan".into(),
            user: "@bot".into(),
            rights: Vec::new(),
            all: false,
            rank: None,
            dry_run: true,
            json: false,
        }
    }

    #[test]
    fn test_default_rights_channel_vs_group() {
        let args = base_args();
        let ch = build_rights_spec(&args, false);
        assert_eq!(ch.enabled_names(), vec!["post_messages"]);
        let grp = build_rights_spec(&args, true);
        assert_eq!(
            grp.enabled_names(),
            vec!["delete_messages", "invite_users", "pin_messages"]
        );
    }

    #[test]
    fn test_explicit_and_all_rights() {
        let mut args = base_args();
        args.rights = vec![CliAdminRight::Post, CliAdminRight::Edit];
        let spec = build_rights_spec(&args, false);
        assert_eq!(spec.enabled_names(), vec!["post_messages", "edit_messages"]);

        args.all = true;
        let full = build_rights_spec(&args, false);
        assert!(full.has(AdminRight::Post));
        assert!(full.has(AdminRight::ManageCall));
        assert!(!full.has(AdminRight::Anonymous));
    }
}
