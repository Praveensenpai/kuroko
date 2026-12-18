pub mod diff;
pub mod spec;
pub mod update;

pub use diff::{BotDiff, DiffAction, FieldDiff};
pub use spec::{BotSpec, BotsConfig, CommandSpec};
pub use update::{UpdateOptions, UpdateOutcome};
