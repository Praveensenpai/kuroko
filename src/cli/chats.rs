use crate::infra::mtproto::AdminRight;
use clap::{Args, Subcommand, ValueEnum};

#[derive(Debug, Subcommand)]
pub enum ChannelSubcommands {
    /// Create a new private or public Telegram broadcast channel
    Create(SpaceCreateArgs),

    /// Delete an existing Telegram channel
    Delete(SpaceDeleteArgs),

    /// List Telegram channels from your account dialogs
    List(SpaceListArgs),

    /// Promote a bot or user to channel administrator
    Promote(SpacePromoteArgs),

    /// Revoke administrator rights from a bot or user in a channel
    Demote(SpaceDemoteArgs),

    /// Add one or more users to a channel (for bots, use `promote`)
    Add(SpaceAddArgs),

    /// Remove a user or bot from a channel
    Remove(SpaceRemoveArgs),
}

#[derive(Debug, Subcommand)]
pub enum GroupSubcommands {
    /// Create a new private or public Telegram supergroup
    Create(SpaceCreateArgs),

    /// Delete an existing Telegram group or supergroup
    Delete(SpaceDeleteArgs),

    /// List Telegram groups and supergroups from your account dialogs
    List(SpaceListArgs),

    /// Promote a bot or user to group administrator
    Promote(SpacePromoteArgs),

    /// Revoke administrator rights from a bot or user in a group
    Demote(SpaceDemoteArgs),

    /// Add one or more users or bots to a group
    Add(SpaceAddArgs),

    /// Remove a user or bot from a group
    Remove(SpaceRemoveArgs),
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum CliAdminRight {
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

impl From<CliAdminRight> for AdminRight {
    fn from(value: CliAdminRight) -> Self {
        match value {
            CliAdminRight::Post => Self::Post,
            CliAdminRight::Edit => Self::Edit,
            CliAdminRight::Delete => Self::Delete,
            CliAdminRight::Ban => Self::Ban,
            CliAdminRight::Invite => Self::Invite,
            CliAdminRight::Pin => Self::Pin,
            CliAdminRight::ChangeInfo => Self::ChangeInfo,
            CliAdminRight::AddAdmins => Self::AddAdmins,
            CliAdminRight::Anonymous => Self::Anonymous,
            CliAdminRight::ManageCall => Self::ManageCall,
        }
    }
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
    /// Target invite link (`https://t.me/+...`), `@username`, ID (`-100...`), or exact title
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

#[derive(Debug, Args)]
pub struct SpacePromoteArgs {
    /// Target invite link (`https://t.me/+...`), `@username`, ID (`-100...`), or exact title
    #[arg(allow_hyphen_values = true)]
    pub target: String,

    /// Bot or user `@username` (or `https://t.me/<username>`) to promote
    pub user: String,

    /// Comma-separated admin rights (defaults to `post` for channels, `delete,invite,pin` for groups)
    #[arg(long = "rights", value_enum, value_delimiter = ',')]
    pub rights: Vec<CliAdminRight>,

    /// Grant all standard admin rights
    #[arg(long)]
    pub all: bool,

    /// Optional custom admin title / rank badge
    #[arg(long)]
    pub rank: Option<String>,

    /// Preview planned promotion without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Output result as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SpaceDemoteArgs {
    /// Target invite link (`https://t.me/+...`), `@username`, ID (`-100...`), or exact title
    #[arg(allow_hyphen_values = true)]
    pub target: String,

    /// Bot or user `@username` (or `https://t.me/<username>`) to demote
    pub user: String,

    /// Confirm revoking administrator rights
    #[arg(long)]
    pub yes: bool,

    /// Preview planned demotion without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Output result as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SpaceAddArgs {
    /// Target invite link (`https://t.me/+...`), `@username`, ID (`-100...`), or exact title
    #[arg(allow_hyphen_values = true)]
    pub target: String,

    /// User or bot `@username`s, `https://t.me/<username>`, or dialog numeric IDs
    #[arg(required = true)]
    pub users: Vec<String>,

    /// Recent messages to forward when adding to a basic group
    #[arg(long, default_value_t = 100)]
    pub fwd_limit: i32,

    /// Preview planned additions without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Output result as JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct SpaceRemoveArgs {
    /// Target invite link (`https://t.me/+...`), `@username`, ID (`-100...`), or exact title
    #[arg(allow_hyphen_values = true)]
    pub target: String,

    /// User or bot `@username`, `https://t.me/<username>`, or dialog numeric ID to remove
    pub user: String,

    /// Confirm removing the member
    #[arg(long)]
    pub yes: bool,

    /// Preview planned removal without executing
    #[arg(long)]
    pub dry_run: bool,

    /// Output result as JSON
    #[arg(long)]
    pub json: bool,
}
