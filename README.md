<div align="center">

# Kuroko

**Manage Telegram bots, command menus, channels, and groups cleanly from one config file or your terminal.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/kuroko/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=telegram&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/kuroko/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/kuroko?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/monitor.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.png" alt="kuroko showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/file-text.svg?color=%2389b4fa" width="16" height="16" /> | **One Config File** | Keep bot names, bios, photos, and command menus inside `bots.toml`. |
| <img src="https://api.iconify.design/lucide/git-compare.svg?color=%23a6e3a1" width="16" height="16" /> | **Preview Before Sync** | See exactly what changes with `kuroko diff` before running `apply`. |
| <img src="https://api.iconify.design/lucide/radio.svg?color=%23cba6f7" width="16" height="16" /> | **Channels & Groups** | Create, list, delete, invite, and manage admins straight from the CLI. |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23f9e2af" width="16" height="16" /> | **Safe Automation** | Reads tokens from env vars, supports `--dry-run`, and emits `--json`. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/kuroko/main/install.sh | bash
```

Update anytime:

```bash
kuroko update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/kuroko.git
cd kuroko && cargo build --release
install -Dm 755 target/release/kuroko ~/.local/bin/kuroko
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
kuroko init                             # Create starter bots.toml
kuroko diff                             # Preview pending bot updates
kuroko apply                            # Sync bots, bios, and commands
kuroko new --name "My Bot" --username my_new_bot
kuroko channel create "Updates" --private
kuroko group create "Team Chat"
```

Channels, groups, avatars, `new`, `send`, and `read` use your Telegram user session (`kuroko login`).

---

## License

Dual-licensed under [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) · [Praveensenpai](https://github.com/Praveensenpai)
