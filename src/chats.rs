//! CLI handlers for `kuroko channel` and `kuroko group` commands.

mod admin;
mod members;

use crate::cli::{
    ChannelSubcommands, GroupSubcommands, SpaceCreateArgs, SpaceDeleteArgs, SpaceListArgs,
};
use crate::infra::mtproto::{
    connect_authorized, create_space, delete_space, list_spaces, resolve_space, CreateSpaceParams,
    SpaceInfo,
};
use anyhow::{bail, Result};
use colored::Colorize;
use serde::Serialize;

#[derive(Debug, Serialize)]
struct DryRunPreview<'a> {
    dry_run: bool,
    action: &'a str,
    kind: &'a str,
    target: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    visibility: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    username: Option<String>,
}

#[derive(Debug, Serialize)]
struct DeleteOutcome<'a> {
    deleted: bool,
    id: i64,
    bot_api_id: i64,
    kind: &'a str,
    title: &'a str,
}

/// Dispatches `kuroko channel ...` subcommands.
pub async fn handle_channel(sub: ChannelSubcommands) -> Result<()> {
    match sub {
        ChannelSubcommands::Create(args) => handle_create(args, false).await,
        ChannelSubcommands::Delete(args) => handle_delete(args, false).await,
        ChannelSubcommands::List(args) => handle_list(args, false).await,
        ChannelSubcommands::Promote(args) => admin::handle_promote(args, false).await,
        ChannelSubcommands::Demote(args) => admin::handle_demote(args, false).await,
        ChannelSubcommands::Add(args) => members::handle_add(args, false).await,
        ChannelSubcommands::Remove(args) => members::handle_remove(args, false).await,
    }
}

/// Dispatches `kuroko group ...` subcommands.
pub async fn handle_group(sub: GroupSubcommands) -> Result<()> {
    match sub {
        GroupSubcommands::Create(args) => handle_create(args, true).await,
        GroupSubcommands::Delete(args) => handle_delete(args, true).await,
        GroupSubcommands::List(args) => handle_list(args, true).await,
        GroupSubcommands::Promote(args) => admin::handle_promote(args, true).await,
        GroupSubcommands::Demote(args) => admin::handle_demote(args, true).await,
        GroupSubcommands::Add(args) => members::handle_add(args, true).await,
        GroupSubcommands::Remove(args) => members::handle_remove(args, true).await,
    }
}

async fn handle_create(args: SpaceCreateArgs, is_group: bool) -> Result<()> {
    let kind_label = if is_group { "supergroup" } else { "channel" };
    if args.dry_run {
        return print_create_dry_run(&args, kind_label);
    }

    let engine = connect_authorized().await?;
    let info = create_space(
        engine.client(),
        CreateSpaceParams {
            title: &args.title,
            about: &args.about,
            public_username: args.public.as_deref(),
            is_group,
        },
    )
    .await?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&info)?);
        return Ok(());
    }

    println!(
        "\n{} Created {} '{}' ({})",
        "✔".green().bold(),
        info.kind.label(),
        info.title.cyan().bold(),
        info.visibility
    );
    print_space_details(&info);
    Ok(())
}

async fn handle_delete(args: SpaceDeleteArgs, want_group: bool) -> Result<()> {
    let kind_label = if want_group { "group" } else { "channel" };
    if args.dry_run {
        return print_delete_dry_run(&args, kind_label);
    }
    if !args.yes {
        bail!("Refusing to delete {kind_label} '{}' without --yes. Re-run with --yes to confirm or --dry-run to preview.", args.target);
    }

    let engine = connect_authorized().await?;
    let resolved = resolve_space(engine.client(), &args.target, want_group).await?;
    delete_space(engine.client(), &resolved).await?;

    if args.json {
        let outcome = DeleteOutcome {
            deleted: true,
            id: resolved.info.id,
            bot_api_id: resolved.info.bot_api_id,
            kind: resolved.info.kind.label(),
            title: &resolved.info.title,
        };
        println!("{}", serde_json::to_string_pretty(&outcome)?);
        return Ok(());
    }

    println!(
        "  {} Deleted {} '{}' (id={}, bot_api_id={})",
        "✔".green().bold(),
        resolved.info.kind.label(),
        resolved.info.title.cyan(),
        resolved.info.id,
        resolved.info.bot_api_id
    );
    Ok(())
}

async fn handle_list(args: SpaceListArgs, want_group: bool) -> Result<()> {
    let engine = connect_authorized().await?;
    let items = list_spaces(engine.client(), want_group).await?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&items)?);
        return Ok(());
    }

    if items.is_empty() {
        let noun = if want_group { "groups" } else { "channels" };
        println!("No {noun} found in your dialogs.");
        return Ok(());
    }

    for item in &items {
        let handle = item
            .username
            .as_deref()
            .map_or_else(|| "private".to_string(), |u| format!("@{u}"));
        let role = if item.creator { " [creator]" } else { "" };
        println!(
            "  • {} ({}, {}, id={}, bot_api_id={}){}",
            item.title.cyan(),
            item.kind.label(),
            handle,
            item.id,
            item.bot_api_id,
            role
        );
    }
    Ok(())
}

fn print_create_dry_run(args: &SpaceCreateArgs, kind_label: &str) -> Result<()> {
    let title = args.title.trim();
    if title.is_empty() {
        bail!("Title cannot be empty");
    }
    let username = args
        .public
        .as_deref()
        .map(crate::infra::mtproto::normalize_username)
        .transpose()?;
    let visibility = if username.is_some() {
        "public"
    } else {
        "private"
    };

    if args.json {
        let preview = DryRunPreview {
            dry_run: true,
            action: "create",
            kind: kind_label,
            target: title,
            visibility: Some(visibility),
            username,
        };
        println!("{}", serde_json::to_string_pretty(&preview)?);
        return Ok(());
    }

    match username {
        Some(u) => println!("[dry-run] Would create public {kind_label} '{title}' as @{u}"),
        None => println!("[dry-run] Would create private {kind_label} '{title}'"),
    }
    Ok(())
}

fn print_delete_dry_run(args: &SpaceDeleteArgs, kind_label: &str) -> Result<()> {
    if args.target.trim().is_empty() {
        bail!("Target cannot be empty");
    }
    if args.json {
        let preview = DryRunPreview {
            dry_run: true,
            action: "delete",
            kind: kind_label,
            target: args.target.trim(),
            visibility: None,
            username: None,
        };
        println!("{}", serde_json::to_string_pretty(&preview)?);
        return Ok(());
    }
    println!(
        "[dry-run] Would resolve and delete {kind_label} '{}'",
        args.target.trim()
    );
    Ok(())
}

fn print_space_details(info: &SpaceInfo) {
    println!("  • ID: {} (Bot API: {})", info.id, info.bot_api_id);
    if let Some(ref username) = info.username {
        println!("  • Username: @{}", username.cyan());
        println!("  • Link: https://t.me/{username}");
    }
    if let Some(ref link) = info.invite_link {
        println!("  • Invite: {}", link.cyan());
    }
}
