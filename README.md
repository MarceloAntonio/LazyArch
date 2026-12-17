# LazyArch
![Release](https://img.shields.io/github/v/release/MarceloAntonio/LazyArch)
![License](https://img.shields.io/github/license/MarceloAntonio/LazyArch)
![Last Commit](https://img.shields.io/github/last-commit/MarceloAntonio/LazyArch)
![Repo Size](https://img.shields.io/github/repo-size/MarceloAntonio/LazyArch)
![Arch Linux](https://img.shields.io/badge/arch-linux-blue)
![Rust](https://img.shields.io/badge/built%20with-rust-orange)

<p align="center">
  <img src="assets/logo.svg" alt="LazyArch logo" width="200"/>
</p>

<p align="center">
  <img src="assets/demo.gif" alt="LazyArch running with --dry-run: the menu, the Hardware category, the plan for Printer Setup and the commands it would run" width="760"/>
</p>

<p align="center"><a href="https://marceloantonio.github.io/LazyArch/">Website</a> · <a href="CHANGELOG.md">Changelog</a> · <a href="https://github.com/MarceloAntonio/LazyArch/issues/new?template=bug_report.yml">Report a bug</a></p>

---

## What is LazyArch?

LazyArch is a tool that automates boring or time-consuming installations and configurations on Arch Linux.

Instead of searching for commands and copying them repeatedly, LazyArch does everything for you. Just select an option, and it installs what you need along with all required dependencies.

The project follows the **KISS (Keep It Simple, Stupid)** philosophy, aiming for simplicity and a hassle-free experience.

> Previously written in Python, LazyArch has been fully rewritten in **Rust** — delivering a single native binary with no runtime dependencies.
> You can view the old repository by clicking [here](https://github.com/MarceloAntonio/LazyArch_old).

---

## What's new in v2.0.0

- `--dry-run`: see every command a feature would run, without changing anything. Works with the menu and any flag
- Before acting, each feature lists what it will install, enable or edit, and asks to continue
- Every command and its result is logged to `~/.cache/lazyarch/lazyarch.log`
- Cleaner menu: done/total per category, finished items greyed out, Esc goes back, Ctrl+C quits cleanly
- Safer hardware setup: NVIDIA cards older than the GTX 16xx are skipped instead of getting a driver that doesn't support them, and LTS/zen kernels get the DKMS driver
- Arch Linux only: EndeavourOS runs after a warning, other derivatives are refused
- `Install.sh` verifies the release's SHA-256 checksum
- Removed: Windows VM (it relied on a third-party container image)

Full list in the [CHANGELOG](CHANGELOG.md).

---

## Features

### Base System
- Pacman configuration (colors, parallel downloads, ILoveCandy), with a backup of `pacman.conf`
- Mirror optimization via reflector, optionally refreshed every week
- Install an AUR helper (yay or paru)
- Automatic time sync (NTP)
- Firewall with ufw (blocks incoming, allows outgoing)

### Hardware
- GPU driver auto-detection and installation (Intel, AMD, NVIDIA, hybrid laptops) + gaming setup (Steam, Wine, Lutris, Gamemode, MangoHud)
- Audio with PipeWire
- Bluetooth setup with optional GUI (Blueman)
- SSD TRIM with automatic weekly timer
- Printer support (CUPS)
- Laptop power management (power-profiles-daemon or TLP)
- zram compressed swap
- CPU microcode (intel-ucode/amd-ucode), only when the mkinitcpio microcode hook is set

### Desktop
- Nerd Fonts installer
- Noto fonts for every language and emoji
- Console tools: Bash completion, tmux, plocate
- Shell switcher (Bash, Zsh, Fish, Nushell, Elvish, Tcsh) with optional Starship prompt and Zsh plugins
- Flatpak + Flathub
- Common apps (browsers, media, office, chat, ...)
- DaVinci Resolve, Free or Studio (via the AUR helper)

### Development
- Programming language installer (Node.js, Go, Python, Java, Rust, PHP, C/C++, Ruby, Elixir, Zig, Lua, .NET)
- Docker + Docker Compose + Buildx
- Git configuration with SSH key generation (ed25519)
- Virtualization with QEMU/KVM and virt-manager

### Maintenance
- System update (pacman, AUR and Flatpak in one go)
- Remove orphaned packages, clean pacman cache (also weekly, automatically), clean journal logs
- Check failed services and boot errors

### Other
- **First Setup** wizard: pick the steps, already done ones start unchecked
- Detects what is already installed/configured (✓ in the menu) and asks before redoing it
- Lists what each feature will install, enable or edit, and asks before doing it
- `--dry-run` shows the exact commands without running them
- Logs every command and its result to `~/.cache/lazyarch/lazyarch.log`
- If a command fails, tells you and asks whether to continue
- Every feature can also run directly from the command line (see Usage)

---

## Requirements

- Arch Linux (EndeavourOS works but is not tested; other derivatives like Manjaro or CachyOS are not supported)
- `pacman` package manager
- `sudo` privileges

---

## Installation

### Option 1: Quick install (recommended)

Downloads the pre-compiled binary directly from GitHub Releases — no Rust or compilation needed.

```bash
curl -fsSL https://raw.githubusercontent.com/MarceloAntonio/LazyArch/refs/heads/main/Install.sh | bash
```

### Option 2: Build from source

Requires Rust installed on your machine.

```bash
git clone https://github.com/MarceloAntonio/LazyArch
cd LazyArch
cargo build --release
./target/release/lazy-arch
```

---

## Usage

After installation, run from anywhere:

```bash
lazy-arch            # Start the interactive menu
```

Not sure what a feature does? Add `--dry-run` to see every command it would run, without changing anything:

```bash
lazy-arch --dry-run              # The menu, in dry-run mode
lazy-arch --dry-run --gaming     # One feature, in dry-run mode
```

You can also bypass the menu and run specific setup modules directly using CLI arguments:

```text
Usage: lazy-arch [OPTION]

Options:
  -v, --version       Show version
  -h, --help          Show this help
  --first-setup       Run the first setup wizard
  --dry-run           Show what would run, change nothing (add to any option)

Base System:
  --pacman            Pacman Configuration
  --mirrors           Update Mirrors
  --aur               Install AUR Helper
  --time-sync         Time Sync (NTP)
  --firewall          Firewall (ufw)

Hardware:
  --gaming            GPU Drivers/Gaming Setup
  --audio             Audio (PipeWire)
  --bluetooth         Bluetooth Setup
  --ssd               SSD Trim Activation
  --printer           Printer Setup
  --power             Laptop Power Management
  --zram              zram (Compressed Swap)
  --microcode         CPU Microcode

Desktop:
  --fonts             Install Nerd Fonts
  --base-fonts        Base Fonts (Noto)
  --shell             Change Shell
  --console           Console Tools
  --flatpak           Flatpak + Flathub
  --apps              Common Apps
  --davinci           DaVinci Resolve (AUR)

Development:
  --languages         Language Installer
  --docker            Docker Setup
  --git               Git Setup
  --virtualization    Virtualization (QEMU/KVM)

Maintenance:
  --update            System Update
  --maintenance       System Maintenance
```

---

## Project Structure

```
src/
├── main.rs        # entry point, checks, CLI flags
├── ui.rs          # colored output, package picker
├── menu.rs        # FEATURES table: menus, flags, --help, First Setup
├── system.rs      # run/sudo, pacman_install, backup, Arch detection
└── features/      # one file per feature: `pub fn run()` and `pub fn done()`
    ├── apps.rs
    ├── audio.rs
    ├── aur.rs
    ├── bluetooth.rs
    ├── davinci.rs
    ├── docker.rs
    ├── flatpak.rs
    ├── fonts.rs
    ├── gaming.rs
    ├── git.rs
    ├── languages.rs
    ├── maintenance.rs
    ├── mirrors.rs
    ├── pacman_config.rs
    ├── power.rs
    ├── printer.rs
    ├── shell.rs
    ├── ssd.rs
    ├── time_sync.rs
    ├── update.rs
    ├── virtualization.rs
    └── zram.rs
```

### Adding a feature

1. Create `src/features/<name>.rs` with a `pub fn run()` and a `pub fn done() -> bool` that checks the system.
2. Add `pub mod <name>;` to `src/features/mod.rs`.
3. Add one line to `FEATURES` in `src/menu.rs` with its category. The menu entry, CLI flag and `--help` text come from it.

Use `system::pacman_install` and `system::sudo`/`system::run` instead of `std::process::Command`, so failures are reported and the user can choose to continue.

---

## Uninstall

```bash
curl -fsSL https://raw.githubusercontent.com/MarceloAntonio/LazyArch/refs/heads/main/Uninstall.sh | bash
```
---

## Notes

- LazyArch is designed exclusively for **Arch Linux-based systems**
- The tool checks your distro and refuses to run on anything but Arch Linux (EndeavourOS asks first)
