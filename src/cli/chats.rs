use clap::{Args, Subcommand};

#[derive(Debug, Subcommand)]
pub enum ChannelSubcommands {
    /// Create a new private or public Telegram broadcast channel
    Create(SpaceCreateArgs),

    /// Delete an existing Telegram channel
    Delete(SpaceDeleteArgs),

    /// List Telegram channels from your account dialogs
    List(SpaceListArgs),
}

#[derive(Debug, Subcommand)]
pub enum GroupSubcommands {
    /// Create a new private or public Telegram supergroup
    Create(SpaceCreateArgs),

    /// Delete an existing Telegram group or supergroup
    Delete(SpaceDeleteArgs),

    /// List Telegram groups and supergroups from your account dialogs
    List(SpaceListArgs),
}

#[derive(Debug, Args)]
pub struct SpaceCreateArgs {
    /// Display title for the new channel or group
    pub title: String,

    /// Make public with this `@username` (without or with leading `@`)
    #[arg(long, conflicts_with = "private")]
    pub public: Option<String>,

    /// Create as private (default when `--public` is omitted)
    #[arg(long)]
    pub private: bool,

    /// Optional description / about text
    #[arg(long, default_value = "")]
    pub about: String,

    /// Preview planned creation without connecting or mutating Telegram
    #[arg(long)]
    pub dry_run: bool,

    /// Output result as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SpaceDeleteArgs {
    /// Target `@username`, numeric ID (bare or `-100...`), or exact title
    #[arg(allow_hyphen_values = true)]
    pub target: String,

    /// Confirm permanent deletion
    #[arg(long)]
    pub yes: bool,

    /// Preview planned deletion without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Output result as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SpaceListArgs {
    /// Output list as JSON
    #[arg(long)]
    pub json: bool,
}
