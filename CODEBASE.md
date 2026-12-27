# CODEBASE.md: kuroko Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/auto_update.rs` (Role: general, Lines: 247)
- **Responsibility**: Core general logic in src/auto_update.rs
- **Imports**: use std :: env , use std :: fs , use std :: io :: { self , IsTerminal } , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: sync :: mpsc :: { self , Receiver } , use std :: thread , use std :: time :: { SystemTime , UNIX_EPOCH } 
- **Public Functions & Signatures**:
  ```rust
  fn spawn_background_check () -> Option < Receiver < String > >
  fn report_if_ready (rx : Option < Receiver < String > >)
  ```

### `src/chats/admin.rs` (Role: general, Lines: 246)
- **Responsibility**: Core general logic in src/chats/admin.rs
- **Imports**: use super :: members :: format_user_label , use crate :: cli :: { SpaceDemoteArgs , SpacePromoteArgs } , use crate :: infra :: mtproto :: { connect_authorized , resolve_space , resolve_user , set_space_admin , AdminRight , AdminRightsSpec , } , use anyhow :: { bail , Result } , use colored :: Colorize , use serde :: Serialize , use std :: collections :: BTreeSet 
- **Public Functions & Signatures**:
  ```rust
  async fn handle_promote (args : SpacePromoteArgs , want_group : bool) -> Result < () >
  async fn handle_demote (args : SpaceDemoteArgs , want_group : bool) -> Result < () >
  ```

### `src/chats/members.rs` (Role: general, Lines: 196)
- **Responsibility**: Core general logic in src/chats/members.rs
- **Imports**: use crate :: cli :: { SpaceAddArgs , SpaceRemoveArgs } , use crate :: infra :: mtproto :: { add_space_members , connect_authorized , normalize_username , remove_space_member , resolve_space , resolve_user , } , use anyhow :: { bail , Result } , use colored :: Colorize , use serde :: Serialize 
- **Public Functions & Signatures**:
  ```rust
  async fn handle_add (args : SpaceAddArgs , want_group : bool) -> Result < () >
  async fn handle_remove (args : SpaceRemoveArgs , want_group : bool) -> Result < () >
  ```

### `src/chats.rs` (Role: general, Lines: 236)
- **Responsibility**: Core general logic in src/chats.rs
- **Imports**: use crate :: cli :: { ChannelSubcommands , GroupSubcommands , SpaceCreateArgs , SpaceDeleteArgs , SpaceListArgs , } , use crate :: infra :: mtproto :: { connect_authorized , create_space , delete_space , list_spaces , resolve_space , CreateSpaceParams , SpaceInfo , } , use anyhow :: { bail , Result } , use colored :: Colorize , use serde :: Serialize 
- **Public Functions & Signatures**:
  ```rust
  async fn handle_channel (sub : ChannelSubcommands) -> Result < () >
  async fn handle_group (sub : GroupSubcommands) -> Result < () >
  ```

### `src/cli/chats.rs` (Role: cli, Lines: 230)
- **Responsibility**: Core cli logic in src/cli/chats.rs
- **Imports**: use crate :: infra :: mtproto :: AdminRight , use clap :: { Args , Subcommand , ValueEnum } 
- **Types & Enums**:
  ```rust
  pub enum ChannelSubcommands
  pub enum GroupSubcommands
  pub enum CliAdminRight
  pub struct SpaceCreateArgs
  pub struct SpaceDeleteArgs
  pub struct SpaceListArgs
  pub struct SpacePromoteArgs
  pub struct SpaceDemoteArgs
  pub struct SpaceAddArgs
  pub struct SpaceRemoveArgs
  ```

### `src/cli.rs` (Role: cli, Lines: 310)
- **Responsibility**: Core cli logic in src/cli.rs
- **Imports**: pub use chats :: * , use crate :: domain :: UpdateOptions , use clap :: { Args , Parser , Subcommand } , use std :: path :: PathBuf 
- **Types & Enums**:
  ```rust
  pub struct Cli
  pub enum Commands
  pub enum BotSubcommands
  pub struct BotSetArgs
  pub struct BotRmArgs
  pub enum CmdSubcommands
  pub struct CmdAddArgs
  pub struct CmdRmArgs
  pub struct CmdListArgs
  pub struct ImportArgs
  pub struct DiffArgs
  pub struct ApplyArgs
  pub struct ListArgs
  pub struct LoginArgs
  pub struct NewArgs
  pub struct SendArgs
  pub struct ReadArgs
  pub struct InitArgs
  pub struct UpdateArgs
  ```
- **Public Functions & Signatures**:
  ```rust
  fn to_domain_options (& self) -> UpdateOptions
  ```

### `src/controller.rs` (Role: general, Lines: 200)
- **Responsibility**: Core general logic in src/controller.rs
- **Imports**: use crate :: domain :: diff :: { BotDiff , DiffAction } , use crate :: domain :: spec :: { BotSpec , BotsConfig } , use crate :: infra :: http :: BotApiClient , use crate :: infra :: mtproto :: { BotFatherClient , MtprotoEngine } , use anyhow :: { bail , Context , Result } , use colored :: Colorize , use std :: path :: Path 
- **Public Functions & Signatures**:
  ```rust
  async fn compute_single_diff (bot_id : & str , bot_spec : & BotSpec) -> Result < BotDiff >
  fn select_target_bots < 'a > (config : & 'a BotsConfig , filter : Option < & str > ,) -> Result < Vec < (String , & 'a BotSpec) > >
  async fn apply_action (bot_id : & str , bot_spec : & BotSpec , action : & DiffAction , http : & BotApiClient , http_only : bool , mtproto : & mut Option < MtprotoEngine > ,) -> Result < () >
  ```

### `src/domain/diff.rs` (Role: domain, Lines: 335)
- **Responsibility**: Core domain logic in src/domain/diff.rs
- **Imports**: use super :: spec :: { BotSpec , CommandSpec } , use serde :: { Deserialize , Serialize } 
- **Types & Enums**:
  ```rust
  pub struct RemoteBotState
  pub enum DiffAction
  pub enum ChangeType
  pub struct FieldDiff
  pub struct CommandDiff
  pub struct BotDiff
  ```
- **Public Functions & Signatures**:
  ```rust
  fn is_in_sync (& self) -> bool
  fn compute (bot_id : & str , desired : & BotSpec , remote : & RemoteBotState) -> Self
  ```

### `src/domain/spec.rs` (Role: domain, Lines: 389)
- **Responsibility**: Core domain logic in src/domain/spec.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use serde :: { Deserialize , Serialize } , use std :: collections :: BTreeMap , use std :: fs , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub struct BotsConfig
  pub struct GlobalSettings
  pub struct TextSpec
  pub struct BotSettingsSpec
  pub struct CommandSpec
  pub struct BotSpec
  ```
- **Public Functions & Signatures**:
  ```rust
  fn from_file < P : AsRef < Path > > (path : P) -> Result < Self >
  fn parse_str (raw : & str) -> Result < Self >
  fn validate (& self) -> Result < () >
  fn save_file < P : AsRef < Path > > (& self , path : P) -> Result < () >
  fn get_or_create_bot (& mut self , id : & str) -> & mut BotSpec
  fn remove_bot (& mut self , id : & str) -> bool
  fn add_or_update_command (& mut self , bot_id : & str , command : & str , description : String ,) -> Result < () >
  fn remove_command (& mut self , bot_id : & str , command : & str) -> bool
  fn resolve_token (& self) -> Option < String >
  fn validate (& self , bot_id : & str) -> Result < () >
  ```

### `src/domain/update.rs` (Role: domain, Lines: 29)
- **Responsibility**: Core domain logic in src/domain/update.rs
- **Imports**: use serde :: Serialize , use std :: path :: PathBuf 
- **Types & Enums**:
  ```rust
  pub struct UpdateOptions
  pub enum UpdateOutcome
  ```

### `src/domain.rs` (Role: domain, Lines: 7)
- **Responsibility**: Core domain logic in src/domain.rs
- **Imports**: pub use diff :: { BotDiff , DiffAction , FieldDiff } , pub use spec :: { BotSpec , BotsConfig , CommandSpec } , pub use update :: { UpdateOptions , UpdateOutcome } 

### `src/infra/config.rs` (Role: infra, Lines: 117)
- **Responsibility**: Core infra logic in src/infra/config.rs
- **Imports**: use anyhow :: { Context , Result } , use serde :: { Deserialize , Serialize } , use std :: fs , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub struct KurokoConfig
  ```
- **Public Functions & Signatures**:
  ```rust
  fn config_dir () -> PathBuf
  fn config_file () -> PathBuf
  fn session_file () -> PathBuf
  fn ensure_dir () -> Result < () >
  fn load () -> Self
  fn save (& self) -> Result < () >
  fn get_api_credentials (& self) -> Option < (i32 , String) >
  fn resolve_path (p : & str) -> PathBuf
  fn resolve_bots_config_path (arg_path : & Path) -> PathBuf
  ```

### `src/infra/http/client.rs` (Role: infra, Lines: 174)
- **Responsibility**: Core infra logic in src/infra/http/client.rs
- **Imports**: use super :: types :: { ApiResponse , SetCommandsPayload , SetDescriptionPayload , SetNamePayload , SetShortDescriptionPayload , TelegramBotCommand , TelegramBotDescription , TelegramBotName , TelegramBotShortDescription , TelegramUser , } , use crate :: domain :: diff :: RemoteBotState , use crate :: domain :: spec :: CommandSpec , use anyhow :: { bail , Context , Result } , use reqwest :: Client , use std :: time :: Duration 
- **Types & Enums**:
  ```rust
  pub struct BotApiClient
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (token : & str) -> Self
  fn token (& self) -> & str
  async fn get_me (& self) -> Result < TelegramUser >
  async fn get_my_name (& self) -> Result < String >
  async fn set_my_name (& self , name : & str) -> Result < () >
  async fn get_my_description (& self) -> Result < String >
  async fn set_my_description (& self , description : & str) -> Result < () >
  async fn get_my_short_description (& self) -> Result < String >
  async fn set_my_short_description (& self , short_description : & str) -> Result < () >
  async fn get_my_commands (& self) -> Result < Vec < CommandSpec > >
  async fn set_my_commands (& self , commands : & [CommandSpec]) -> Result < () >
  async fn fetch_remote_state (& self) -> Result < RemoteBotState >
  ```

### `src/infra/http/types.rs` (Role: infra, Lines: 57)
- **Responsibility**: Core infra logic in src/infra/http/types.rs
- **Imports**: use serde :: { Deserialize , Serialize } 
- **Types & Enums**:
  ```rust
  pub struct ApiResponse
  pub struct TelegramUser
  pub struct TelegramBotCommand
  pub struct TelegramBotName
  pub struct TelegramBotDescription
  pub struct TelegramBotShortDescription
  pub struct SetNamePayload
  pub struct SetDescriptionPayload
  pub struct SetShortDescriptionPayload
  pub struct SetCommandsPayload
  ```

### `src/infra/http.rs` (Role: infra, Lines: 4)
- **Responsibility**: Core infra logic in src/infra/http.rs
- **Imports**: pub use client :: BotApiClient 

### `src/infra/mtproto/admin.rs` (Role: infra, Lines: 169)
- **Responsibility**: Core infra logic in src/infra/mtproto/admin.rs
- **Imports**: use super :: space_types :: { normalize_username , AdminRight , AdminRightsSpec , DeleteTarget , ResolvedSpace , } , use anyhow :: { bail , Context , Result } , use grammers_client :: peer :: Peer , use grammers_client :: { tl , Client } , use grammers_session :: types :: PeerRef 
- **Types & Enums**:
  ```rust
  pub struct ResolvedUser
  ```
- **Public Functions & Signatures**:
  ```rust
  async fn resolve_user (client : & Client , raw : & str) -> Result < ResolvedUser >
  async fn set_space_admin (client : & Client , space : & ResolvedSpace , user : & ResolvedUser , rights : & AdminRightsSpec ,) -> Result < () >
  async fn add_space_members (client : & Client , space : & ResolvedSpace , users : & [ResolvedUser] , fwd_limit : i32 ,) -> Result < () >
  async fn remove_space_member (client : & Client , space : & ResolvedSpace , user : & ResolvedUser ,) -> Result < () >
  ```

### `src/infra/mtproto/botfather.rs` (Role: infra, Lines: 206)
- **Responsibility**: Core infra logic in src/infra/mtproto/botfather.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use grammers_client :: message :: InputMessage , use grammers_client :: Client , use grammers_session :: types :: PeerRef , use std :: path :: Path , use std :: time :: Duration , use tokio :: time :: sleep 
- **Types & Enums**:
  ```rust
  pub struct BotFatherClient
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (client : & 'a Client) -> Self
  async fn get_botfather_peer (& self) -> Result < PeerRef >
  async fn upload_bot_avatar < P : AsRef < Path > > (& self , bot_username : & str , image_path : P ,) -> Result < () >
  async fn upload_bot_cover < P : AsRef < Path > > (& self , bot_username : & str , media_path : P ,) -> Result < () >
  async fn toggle_privacy_mode (& self , bot_username : & str , enabled : bool) -> Result < () >
  async fn toggle_group_joining (& self , bot_username : & str , enabled : bool) -> Result < () >
  async fn create_new_bot (& self , display_name : & str , username : & str) -> Result < String >
  fn extract_token_from_botfather_response (text : & str) -> Option < String >
  ```

### `src/infra/mtproto/channels.rs` (Role: infra, Lines: 379)
- **Responsibility**: Core infra logic in src/infra/mtproto/channels.rs
- **Imports**: use super :: space_types :: { extract_invite_hash , extract_tme_username , normalize_username , parse_target_id , to_bot_api_id , CreateSpaceParams , DeleteTarget , ResolvedSpace , SpaceInfo , SpaceKind , } , use anyhow :: { bail , Context , Result } , use grammers_client :: peer :: Peer , use grammers_client :: { tl , Client } , use grammers_session :: types :: PeerRef 
- **Public Functions & Signatures**:
  ```rust
  async fn create_space (client : & Client , params : CreateSpaceParams < '_ >) -> Result < SpaceInfo >
  async fn list_spaces (client : & Client , want_group : bool) -> Result < Vec < SpaceInfo > >
  async fn resolve_space (client : & Client , target : & str , want_group : bool ,) -> Result < ResolvedSpace >
  async fn delete_space (client : & Client , space : & ResolvedSpace) -> Result < () >
  ```

### `src/infra/mtproto/chat.rs` (Role: infra, Lines: 152)
- **Responsibility**: Core infra logic in src/infra/mtproto/chat.rs
- **Imports**: use crate :: infra :: config :: KurokoConfig , use crate :: infra :: mtproto :: MtprotoEngine , use anyhow :: { bail , Context , Result } , use grammers_client :: message :: Message , use grammers_client :: tl , use grammers_client :: Client , use grammers_session :: types :: PeerRef , use std :: time :: { Duration , Instant } , use tokio :: time :: sleep 
- **Public Functions & Signatures**:
  ```rust
  async fn connect_authorized () -> Result < MtprotoEngine >
  async fn resolve_peer (client : & Client , username : & str) -> Result < PeerRef >
  fn render_message (msg : & Message) -> String
  async fn send_and_wait (client : & Client , peer : PeerRef , text : & str , timeout : Duration ,) -> Result < () >
  async fn read_latest (client : & Client , peer : PeerRef , count : usize) -> Result < () >
  ```

### `src/infra/mtproto/client.rs` (Role: infra, Lines: 89)
- **Responsibility**: Core infra logic in src/infra/mtproto/client.rs
- **Imports**: use super :: session :: load_or_create_session , use crate :: infra :: config :: KurokoConfig , use anyhow :: { bail , Context , Result } , use dialoguer :: Password , use grammers_client :: { Client , SenderPool } 
- **Types & Enums**:
  ```rust
  pub struct MtprotoEngine
  ```
- **Public Functions & Signatures**:
  ```rust
  async fn connect (api_id : i32 , api_hash : & str) -> Result < Self >
  fn client (& self) -> & Client
  async fn is_authorized (& self) -> Result < bool >
  async fn login_interactive (& self) -> Result < () >
  ```

### `src/infra/mtproto/session.rs` (Role: infra, Lines: 14)
- **Responsibility**: Core infra logic in src/infra/mtproto/session.rs
- **Imports**: use anyhow :: { Context , Result } , use grammers_session :: storages :: SqliteSession , use std :: path :: Path , use std :: sync :: Arc 
- **Public Functions & Signatures**:
  ```rust
  async fn load_or_create_session < P : AsRef < Path > > (path : P) -> Result < Arc < SqliteSession > >
  ```

### `src/infra/mtproto/space_types.rs` (Role: infra, Lines: 267)
- **Responsibility**: Core infra logic in src/infra/mtproto/space_types.rs
- **Imports**: use anyhow :: { bail , Result } , use grammers_session :: types :: PeerRef , use serde :: Serialize , use std :: collections :: BTreeSet 
- **Types & Enums**:
  ```rust
  pub enum SpaceKind
  pub struct SpaceInfo
  pub struct CreateSpaceParams
  pub enum DeleteTarget
  pub struct ResolvedSpace
  pub enum AdminRight
  pub struct AdminRightsSpec
  ```
- **Public Functions & Signatures**:
  ```rust
  const fn label (self) -> & 'static str
  const fn label (self) -> & 'static str
  const fn all_standard () -> & 'static [Self]
  fn has (& self , right : AdminRight) -> bool
  fn enabled_names (& self) -> Vec < & 'static str >
  fn normalize_username (raw : & str) -> Result < String >
  fn extract_invite_hash (raw : & str) -> Option < & str >
  fn extract_tme_username (raw : & str) -> Option < & str >
  fn parse_target_id (raw : & str) -> Option < i64 >
  const fn to_bot_api_id (bare_id : i64 , kind : SpaceKind) -> i64
  ```

### `src/infra/mtproto.rs` (Role: infra, Lines: 20)
- **Responsibility**: Core infra logic in src/infra/mtproto.rs
- **Imports**: pub use admin :: { add_space_members , remove_space_member , resolve_user , set_space_admin , ResolvedUser , } , pub use botfather :: BotFatherClient , pub use channels :: { create_space , delete_space , list_spaces , resolve_space } , pub use chat :: { connect_authorized , read_latest , resolve_peer , send_and_wait } , pub use client :: MtprotoEngine , pub use space_types :: { extract_invite_hash , extract_tme_username , normalize_username , parse_target_id , to_bot_api_id , AdminRight , AdminRightsSpec , CreateSpaceParams , DeleteTarget , ResolvedSpace , SpaceInfo , SpaceKind , } 

### `src/infra/updater/asset.rs` (Role: infra, Lines: 135)
- **Responsibility**: Core infra logic in src/infra/updater/asset.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use sha2 :: { Digest , Sha256 } , use std :: fmt :: Write as _ , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn http_client () -> Result < reqwest :: Client >
  async fn latest_tag (client : & reqwest :: Client) -> Result < String >
  fn asset_name () -> Result < String >
  async fn download (client : & reqwest :: Client , tag : & str , asset : & str) -> Result < Vec < u8 > >
  async fn verify (client : & reqwest :: Client , tag : & str , asset : & str , archive : & [u8] ,) -> Result < () >
  fn check_checksum (artifact : & str , expected : & str , archive : & [u8]) -> Result < () >
  ```

### `src/infra/updater/replace.rs` (Role: infra, Lines: 153)
- **Responsibility**: Core infra logic in src/infra/updater/replace.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use std :: fs , use std :: io :: { self , Cursor , Read } , use std :: os :: unix :: fs :: PermissionsExt , use std :: path :: { Path , PathBuf } 
- **Public Functions & Signatures**:
  ```rust
  fn extract_binary (asset : & str , archive : & [u8]) -> Result < Vec < u8 > >
  fn replace_binary (target : & Path , bytes : & [u8]) -> io :: Result < () >
  fn sync_secondaries (primary : & Path)
  ```

### `src/infra/updater.rs` (Role: infra, Lines: 82)
- **Responsibility**: Core infra logic in src/infra/updater.rs
- **Imports**: use crate :: domain :: { UpdateOptions , UpdateOutcome } , use anyhow :: { bail , Context , Result } , use std :: io :: ErrorKind , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub struct Updater
  ```
- **Public Functions & Signatures**:
  ```rust
  async fn run (opts : & UpdateOptions) -> Result < UpdateOutcome >
  ```

### `src/infra.rs` (Role: infra, Lines: 9)
- **Responsibility**: Core infra logic in src/infra.rs
- **Imports**: pub use config :: KurokoConfig , pub use http :: BotApiClient , pub use mtproto :: MtprotoEngine , pub use updater :: Updater 

### `src/lib.rs` (Role: general, Lines: 7)
- **Responsibility**: Core general logic in src/lib.rs

### `src/main.rs` (Role: general, Lines: 353)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use anyhow :: { Context , Result } , use clap :: Parser , use colored :: Colorize , use kuroko :: cli :: { ApplyArgs , Cli , Commands , DiffArgs , InitArgs , ListArgs , LoginArgs , NewArgs , ReadArgs , SendArgs , UpdateArgs , } , use kuroko :: controller :: { apply_action , compute_single_diff , select_target_bots } , use kuroko :: domain :: diff :: BotDiff , use kuroko :: domain :: spec :: BotsConfig , use kuroko :: infra :: config :: KurokoConfig , use kuroko :: infra :: http :: BotApiClient , use kuroko :: infra :: mtproto :: { BotFatherClient , MtprotoEngine } , use kuroko :: infra :: Updater , use kuroko :: ui :: table :: FleetBotRow , use kuroko :: ui :: { print_update_report , render_diff , render_fleet_table } , use std :: fs , use std :: time :: Duration 

### `src/mutate.rs` (Role: general, Lines: 272)
- **Responsibility**: Core general logic in src/mutate.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use colored :: Colorize , use std :: fs , use std :: path :: Path , use crate :: cli :: { BotRmArgs , BotSetArgs , CmdAddArgs , CmdListArgs , CmdRmArgs , ImportArgs } , use crate :: domain :: spec :: { BotsConfig , TextSpec } , use crate :: infra :: config :: resolve_bots_config_path , use crate :: infra :: http :: client :: BotApiClient 
- **Public Functions & Signatures**:
  ```rust
  fn handle_bot_set (args : & BotSetArgs) -> Result < () >
  fn handle_bot_rm (args : & BotRmArgs) -> Result < () >
  fn handle_cmd_add (args : & CmdAddArgs) -> Result < () >
  fn handle_cmd_rm (args : & CmdRmArgs) -> Result < () >
  fn handle_cmd_list (args : & CmdListArgs) -> Result < () >
  async fn handle_import (args : ImportArgs) -> Result < () >
  ```

### `src/ui/diff_view.rs` (Role: tui, Lines: 97)
- **Responsibility**: Core tui logic in src/ui/diff_view.rs
- **Imports**: use crate :: domain :: diff :: { BotDiff , ChangeType , CommandDiff , FieldDiff } , use colored :: Colorize 
- **Public Functions & Signatures**:
  ```rust
  fn render_diff (diff : & BotDiff)
  ```

### `src/ui/table.rs` (Role: tui, Lines: 69)
- **Responsibility**: Core tui logic in src/ui/table.rs
- **Imports**: use colored :: Colorize 
- **Types & Enums**:
  ```rust
  pub struct FleetBotRow
  ```
- **Public Functions & Signatures**:
  ```rust
  fn render_fleet_table (rows : & [FleetBotRow])
  ```

### `src/ui/update_report.rs` (Role: tui, Lines: 51)
- **Responsibility**: Core tui logic in src/ui/update_report.rs
- **Imports**: use crate :: domain :: UpdateOutcome , use colored :: Colorize 
- **Public Functions & Signatures**:
  ```rust
  fn print_update_report (outcome : & UpdateOutcome)
  ```

### `src/ui.rs` (Role: tui, Lines: 7)
- **Responsibility**: Core tui logic in src/ui.rs
- **Imports**: pub use diff_view :: render_diff , pub use table :: render_fleet_table , pub use update_report :: print_update_report 

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
