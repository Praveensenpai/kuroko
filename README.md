<div align="center">

# <img src="https://api.iconify.design/lucide/bot.svg?color=%23cba6f7" width="28" height="28" align="absmiddle" /> Kuroko (黒子)

Manage Telegram bots, command menus, channels, and groups from your terminal.

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/kuroko/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Guide-a6e3a1?style=for-the-badge&logo=rocket&logoColor=1e1e2e)](#quick-start)
[![Commands](https://img.shields.io/badge/CLI-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#commands)
[![Report Issue](https://img.shields.io/badge/Support-Report_Bug-f38ba8?style=for-the-badge&logo=githubactions&logoColor=1e1e2e)](https://github.com/Praveensenpai/kuroko/issues)

![Rust](https://img.shields.io/badge/Rust-2021_Edition-DEA584?style=flat-square&logo=rust&logoColor=black)
![Linux](https://img.shields.io/badge/Linux-x86__64-FCC624?style=flat-square&logo=linux&logoColor=black)
![Telegram](https://img.shields.io/badge/Telegram-Bot_API_%2B_MTProto-24A1DE?style=flat-square&logo=telegram&logoColor=white)
![License](https://img.shields.io/badge/License-MIT_%2F_Apache--2.0-a6e3a1?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/file-text.svg?color=%2389b4fa" width="16" height="16" /> | **Bot Fleet Config** | Keep bot names, bios, and command menus in one `bots.toml` file. |
| <img src="https://api.iconify.design/lucide/git-compare.svg?color=%23a6e3a1" width="16" height="16" /> | **Preview Before Sync** | Check exact additions and updates with `kuroko diff` before applying. |
| <img src="https://api.iconify.design/lucide/image.svg?color=%23f9e2af" width="16" height="16" /> | **Avatars & Covers** | Upload bot profile photos and intro covers automatically via `@BotFather`. |
| <img src="https://api.iconify.design/lucide/radio.svg?color=%23cba6f7" width="16" height="16" /> | **Channels & Groups** | Create private or public channels and supergroups, list dialogs, or delete them. |
| <img src="https://api.iconify.design/lucide/message-square.svg?color=%2389dceb" width="16" height="16" /> | **Direct Chat & BotFather** | Provision bots (`kuroko new`), send messages, and read replies from the CLI. |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23a6e3a1" width="16" height="16" /> | **Safe Automation** | Store tokens as `env:VAR_NAME` references and preview actions with `--dry-run`. |

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/kuroko/main/install.sh | bash
```

<details>
<summary>Build from source (developers)</summary>

Requires Rust 1.85+ (`cargo`):

```bash
git clone https://github.com/Praveensenpai/kuroko.git
cd kuroko
cargo build --release
install -Dm 755 target/release/kuroko ~/.local/bin/kuroko
```

</details>

### 1. Set Up Bot Configuration

```bash
# Create a starter bots.toml
kuroko init --output bots.toml

# Or import existing bots automatically
kuroko import --auto
```

### 2. Connect User Session (For Channels, Groups & BotFather)

Channel/group management, avatars, covers, `new`, `send`, and `read` use your Telegram user session:

```bash
export TELEGRAM_API_ID="123456"
export TELEGRAM_API_HASH="0123456789abcdef0123456789abcdef"
kuroko login
```

---

## <img src="https://api.iconify.design/lucide/list.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Commands

### Channels & Groups

```bash
# Create a private channel (prints channel ID and invite link)
kuroko channel create "My Private Channel" --private

# Create a public channel with a @username
kuroko channel create "My Public Channel" --public my_channel

# Create a private or public supergroup
kuroko group create "Team Chat"
kuroko group create "Community Chat" --public my_community

# List channels or groups in your dialogs
kuroko channel list
kuroko group list

# Preview or confirm deletion (by invite link, @username, ID, -100... Bot API ID, or exact title)
kuroko channel delete -1001234567890 --dry-run
kuroko channel delete -1001234567890 --yes
kuroko group delete @my_community --yes

# Promote or demote bots/users as channel or group admins
kuroko channel promote "https://t.me/+MTuTsr5CT9c3YWNl" @my_bot
kuroko channel promote @my_channel @my_bot --rights post,edit,delete --rank Publisher
kuroko group promote "Team Chat" @my_bot --all
kuroko channel demote @my_channel @my_bot --yes

# Add or remove members (users or bots in groups; users in channels)
kuroko group add "Team Chat" @alice @my_bot
kuroko channel add @my_channel @alice
kuroko group remove "Team Chat" @alice --yes
```

All `channel` and `group` subcommands support `--json`, and mutating actions support `--dry-run`.

### Bot Fleet & Commands

```bash
# Add or update a bot entry
kuroko bot set my_bot \
  --name "My Bot" \
  --token "env:MY_BOT_TOKEN" \
  --desc "Automated Telegram helper." \
  --short-desc "Telegram helper."

# Manage bot slash commands
kuroko cmd add my_bot status "Show system status"
kuroko cmd list my_bot
kuroko cmd rm my_bot status

# Preview changes and sync with Telegram
kuroko diff
kuroko apply --http-only
kuroko apply
kuroko list
```

### BotFather, User Messaging & Self-Update

```bash
# Create a new bot via @BotFather
kuroko new --name "My Bot" --username my_new_bot

# Send a message and read replies
kuroko send @BotFather "/mybots"
kuroko read @BotFather -n 5

# Check for or install the latest kuroko release
kuroko update --check
kuroko update
```

---

## License

Dual-licensed under [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) — © Praveen Senpai ([@Praveensenpai](https://github.com/Praveensenpai))
