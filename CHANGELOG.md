# Changelog

## [2.1.0] - 2026-12-17

### Added
- Firewall (`--firewall`): ufw that blocks incoming connections, keeps SSH open if the SSH server is enabled
- CPU Microcode (`--microcode`): intel-ucode or amd-ucode, only when the mkinitcpio `microcode` hook is set, the boot loader is never touched
- Base Fonts (`--base-fonts`): Noto fonts for every language and emoji
- Console Tools (`--console`): Bash completion, tmux and plocate with a daily file index
- Container test (`tests/docker`) that runs real features in a throwaway Arch, also in CI

### Changed
- System Update and System Maintenance list what they will do and ask before acting, like every other feature
- Bluetooth Setup adds PipeWire's Bluetooth audio when PipeWire is installed, instead of asking
- Passing more than one option (`lazy-arch --gaming --audio`) is an error instead of running only the first

### Fixed
- Update Mirrors backs up `/etc/pacman.d/mirrorlist` before reflector rewrites it
- Pacman Configuration adds ILoveCandy even when a commented `#ILoveCandy` line exists
- Check Failed Services & Errors shows its output in `--dry-run` and a failed check no longer stops to ask whether to continue
- A shell config or build folder that can't be written shows an error instead of crashing

## [2.0.0] - 2026-12-16

### Added
- Bug report template that asks for the distro, version and log
- Before acting, each feature lists what it will install, enable or edit and asks to continue
- `--dry-run`: shows every command a feature would run and changes nothing. Works with the menu and any flag
- A log of every command and its result in `~/.cache/lazyarch/lazyarch.log` (the previous run is kept as `.log.1`)
- Project website at marceloantonio.github.io/LazyArch, and a new logo

### Changed
- Menu redraws on a clean screen, shows done/total per category, greys out finished items, and Esc goes back (or quits from the main menu)
- Only Arch Linux is supported. EndeavourOS runs after a warning, other derivatives (Manjaro, CachyOS...) are refused
- Docker Setup warns that the docker group is root-equivalent and asks before adding you to it

### Removed
- Windows VM (`--windows`): it relied on a third-party container image (dockurr/windows)

### Fixed
- Ctrl+C or a closed terminal quits cleanly ("Cancelled.") instead of panicking or leaving the cursor hidden
- AUR helper is built under `~/.cache/lazyarch` instead of a fixed `/tmp` path
- Git Setup installs openssh, so SSH key generation works on a fresh install
- NVIDIA on linux-lts, linux-zen or linux-hardened uses nvidia-open-dkms and the kernel headers
- NVIDIA cards older than the GTX 16xx series no longer get nvidia-open (black screen); Gaming Setup warns and skips the driver
- GPU detection no longer runs pacman to install pciutils every time
- Virtualization installs `iptables` (it now uses nft and replaced `iptables-nft`)
- Install.sh downloads to a private temp dir and verifies the release's SHA-256 checksum

## [1.1.0] - 2026-10-09

### Added
- Bug report template that asks for the distro, version and log
- Before acting, each feature lists what it will install, enable or edit and asks to continue
- `--dry-run`: shows every command a feature would run and changes nothing. Works with the menu and any flag
- Menu grouped into category submenus
- Audio (PipeWire), Time Sync (NTP), Printer (CUPS), Flatpak + Flathub, Common Apps
- Laptop power management (power-profiles-daemon or TLP) and zram
- Starship prompt and Zsh plugins in Change Shell
- Virtualization (QEMU/KVM + virt-manager) and Windows VM (dockurr/windows + RDP)
- DaVinci Resolve through the AUR helper
- System Update (pacman, AUR, Flatpak), weekly mirror refresh and pacman cache cleanup timers
- Status checker: the menu marks finished features with ✓ and asks before running them again
- First Setup starts with already done steps unchecked
- Fonts and Languages pre-select what's already installed

### Added
- Bug report template that asks for the distro, version and log
- Before acting, each feature lists what it will install, enable or edit and asks to continue
- `--dry-run`: shows every command a feature would run and changes nothing. Works with the menu and any flag
- A log of every command and its result in `~/.cache/lazyarch/lazyarch.log` (the previous run is kept as `.log.1`)

### Changed
- Menu redraws on a clean screen, shows done/total per category, greys out finished items, and Esc goes back (or quits from the main menu)
- Only Arch Linux is supported. EndeavourOS runs after a warning, other derivatives (Manjaro, CachyOS...) are refused
- Failed commands are now reported and LazyArch asks whether to continue (they used to be ignored)
- pacman shows what it will install and asks for confirmation (no more `--noconfirm`)
- Mirrors: reflector picks the fastest mirrors automatically instead of a fixed country list
- AUR: choose between yay and paru
- GPU: drivers are installed for every detected GPU (hybrid laptops), NVIDIA uses `nvidia-open`
- `/etc/pacman.conf` is backed up to `/etc/pacman.conf.bak` before the first edit
- Arch/root checks also apply to CLI flags

### Added
- Bug report template that asks for the distro, version and log
- Before acting, each feature lists what it will install, enable or edit and asks to continue
- `--dry-run`: shows every command a feature would run and changes nothing. Works with the menu and any flag
- A log of every command and its result in `~/.cache/lazyarch/lazyarch.log` (the previous run is kept as `.log.1`)

### Changed
- Menu redraws on a clean screen, shows done/total per category, greys out finished items, and Esc goes back (or quits from the main menu)
- Only Arch Linux is supported. EndeavourOS runs after a warning, other derivatives (Manjaro, CachyOS...) are refused
- Docker Setup warns that the docker group is root-equivalent and asks before adding you to it

### Fixed
- Ctrl+C or a closed terminal quits cleanly ("Cancelled.") instead of panicking or leaving the cursor hidden
- Multilib is enabled before installing lib32 drivers
- `pacman -Sy` partial upgrades replaced with `pacman -Syu`
- ILoveCandy no longer duplicated on each run of the pacman configuration
- Rust install failed because of the nonexistent `cargo` package

### Removed
- Firewall, Desktop/WM installer, LazyVim and Proton-GE features
- Docker test environment and PKGBUILD

## [1.0.0]

### Added
- Bug report template that asks for the distro, version and log
- Before acting, each feature lists what it will install, enable or edit and asks to continue
- `--dry-run`: shows every command a feature would run and changes nothing. Works with the menu and any flag
- Pacman configuration (colors, parallel downloads, ILoveCandy)
- Mirror optimization via reflector
- AUR helper installation (yay)
- GPU driver auto-detection (Intel, AMD, NVIDIA)
- Gaming setup (Steam, Wine, Lutris, Gamemode, MangoHud, Proton-GE)
- Bluetooth setup with Blueman and PipeWire
- SSD TRIM activation
- Desktop/WM installer (i3, Hyprland, bspwm, GNOME, KDE Plasma)
- Nerd Fonts installer
- Shell switcher (Bash, Zsh, Fish)
- LazyVim with Catppuccin theme
- Programming language installer
- Docker + Compose + Buildx
- Git configuration + SSH key generation
- UFW firewall with profiles
- System maintenance tools
- First Setup wizard
- Colored terminal output
- `--version` and `--help` flags
- Arch/Arch-based distro detection
- Root execution prevention
