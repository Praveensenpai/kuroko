pub mod admin;
pub mod botfather;
pub mod channels;
pub mod chat;
pub mod client;
pub mod session;
pub mod space_types;

pub use admin::{
    add_space_members, remove_space_member, resolve_user, set_space_admin, ResolvedUser,
};
pub use botfather::BotFatherClient;
pub use channels::{create_space, delete_space, list_spaces, resolve_space};
pub use chat::{connect_authorized, read_latest, resolve_peer, send_and_wait};
pub use client::MtprotoEngine;
pub use space_types::{
    extract_invite_hash, extract_tme_username, normalize_username, parse_target_id, to_bot_api_id,
    AdminRight, AdminRightsSpec, CreateSpaceParams, DeleteTarget, ResolvedSpace, SpaceInfo,
    SpaceKind,
};
