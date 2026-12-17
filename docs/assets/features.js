// Every feature of LazyArch, taken from src/menu.rs and src/features/*.rs.
// `plan` is what the "This will:" summary shows; `run` is what --dry-run prints.
// Where a feature asks questions first (GPU, shell, apps), the plan shows one typical answer.
export const CATEGORIES = [
  {
    name: "Base System",
    features: [
      {
        name: "Pacman Configuration", flag: "--pacman", checked: true,
        about: "Turns on colours, parallel downloads and the progress bar in pacman, plus the Pac-Man ILoveCandy bar.",
        plan: [["Edit", "/etc/pacman.conf"], ["Turn on", "colors, parallel downloads, progress bar, ILoveCandy"]],
        run: [
          "sudo cp /etc/pacman.conf /etc/pacman.conf.bak",
          "sudo sed -i -e s/^#Color/Color/ -e s/^#ParallelDownloads/ParallelDownloads/ /etc/pacman.conf",
          "sudo sed -i /^Color$/a ILoveCandy /etc/pacman.conf",
        ],
      },
      {
        name: "Update Mirrors", flag: "--mirrors", checked: true,
        about: "Ranks the 20 most recently synced HTTPS mirrors by speed with reflector, and can refresh them every week.",
        plan: [["Install", "reflector"], ["Edit", "/etc/pacman.d/mirrorlist"], ["Run", "full system upgrade (pacman -Syu)"]],
        run: [
          "sudo pacman -S --needed reflector",
          "sudo reflector --latest 20 --protocol https --sort rate --save /etc/pacman.d/mirrorlist",
          "sudo pacman -Syu",
        ],
      },
      {
        name: "Install AUR Helper", flag: "--aur", checked: true,
        about: "Builds yay or paru from the AUR, in your own cache folder, so you can install community packages.",
        plan: [["Install", "base-devel, git"], ["Build", "yay from aur.archlinux.org (makepkg, then installs it with pacman)"]],
        run: [
          "sudo pacman -S --needed base-devel git",
          "git clone https://aur.archlinux.org/yay.git ~/.cache/lazyarch/yay",
          "makepkg -si -D ~/.cache/lazyarch/yay",
        ],
      },
      {
        name: "Time Sync (NTP)", flag: "--time-sync", checked: true,
        about: "Keeps the clock right with systemd's network time sync. Handy when you dual boot.",
        plan: [["Enable", "automatic time sync (NTP)"]],
        run: ["sudo timedatectl set-ntp true"],
      },
      {
        name: "Firewall (ufw)", flag: "--firewall", checked: false,
        about: "Blocks incoming connections and allows outgoing. If the SSH server is enabled it also allows SSH (rate-limited) so you are not locked out. Skipped if firewalld is enabled.",
        plan: [["Install", "ufw"], ["Set", "block incoming connections, allow outgoing"], ["Enable", "ufw.service"]],
        run: [
          "sudo pacman -S --needed ufw",
          "sudo ufw default deny incoming",
          "sudo ufw default allow outgoing",
          "sudo ufw enable",
          "sudo systemctl enable --now ufw.service",
        ],
      },
    ],
  },
  {
    name: "Hardware",
    features: [
      {
        name: "GPU Drivers/Gaming Setup", flag: "--gaming", checked: true,
        about: "Finds every GPU in the machine, installs its drivers, and adds Steam, Wine, Lutris, Gamemode and MangoHud. Old NVIDIA cards are skipped, not broken.",
        plan: [
          ["Edit", "/etc/pacman.conf (turn on multilib for 32-bit games)"],
          ["Run", "full system upgrade (pacman -Syu)"],
          ["Install", "mesa, vulkan-radeon, xf86-video-amdgpu, lib32-mesa, lib32-vulkan-radeon, steam, wine, winetricks, lutris, gamemode, mangohud"],
        ],
        run: [
          "sudo cp /etc/pacman.conf /etc/pacman.conf.bak",
          "sudo sed -i -e s/^#\\[multilib\\]/[multilib]/ -e /^\\[multilib\\]/{n;s/^#//} /etc/pacman.conf",
          "sudo pacman -Syu",
          "sudo pacman -S --needed lib32-mesa lib32-vulkan-radeon mesa vulkan-radeon xf86-video-amdgpu steam wine winetricks lutris gamemode lib32-gamemode mangohud lib32-mangohud",
        ],
      },
      {
        name: "Audio (PipeWire)", flag: "--audio", checked: true,
        about: "Installs PipeWire with its PulseAudio, ALSA and JACK layers, so every app finds a sound server.",
        plan: [["Install", "pipewire, wireplumber, pipewire-pulse, pipewire-alsa, pipewire-jack"]],
        run: ["sudo pacman -S --needed pipewire wireplumber pipewire-pulse pipewire-alsa pipewire-jack"],
      },
      {
        name: "Bluetooth Setup", flag: "--bluetooth", checked: true,
        about: "Installs BlueZ, offers the Blueman manager, and switches the Bluetooth service on.",
        plan: [["Install", "bluez, bluez-utils, blueman, pipewire-pulse"], ["Enable", "bluetooth.service"]],
        run: ["sudo pacman -S --needed bluez bluez-utils blueman pipewire-pulse", "sudo systemctl enable --now bluetooth"],
      },
      {
        name: "SSD Trim Activation", flag: "--ssd", checked: true,
        about: "Runs TRIM once now and schedules it every week, so your SSD stays fast.",
        plan: [["Run", "TRIM on all mounted SSDs (fstrim -av)"], ["Enable", "fstrim.timer (weekly TRIM)"]],
        run: ["sudo fstrim -av", "sudo systemctl enable --now fstrim.timer"],
      },
      {
        name: "Printer Setup", flag: "--printer", checked: true,
        about: "Installs CUPS and a printer settings app, and starts the print service.",
        plan: [["Install", "cups, system-config-printer"], ["Enable", "cups.service"]],
        run: ["sudo pacman -S --needed cups system-config-printer", "sudo systemctl enable --now cups.service"],
      },
      {
        name: "Laptop Power Management", flag: "--power", checked: true,
        about: "Sets up power-profiles-daemon or TLP for longer battery life. Skipped on machines without a battery.",
        plan: [["Install", "power-profiles-daemon"], ["Enable", "power-profiles-daemon.service"]],
        run: ["sudo pacman -S --needed power-profiles-daemon", "sudo systemctl enable --now power-profiles-daemon.service"],
      },
      {
        name: "zram (Compressed Swap)", flag: "--zram", checked: true,
        about: "Adds compressed swap in RAM, half your memory up to 8 GB, so a busy machine stays responsive.",
        plan: [["Install", "zram-generator"], ["Write", "/etc/systemd/zram-generator.conf"], ["Start", "compressed swap in RAM (half your RAM, up to 8 GB)"]],
        run: [
          "sudo pacman -S --needed zram-generator",
          "[dry-run] would write /etc/systemd/zram-generator.conf",
          "sudo systemctl daemon-reload",
          "sudo systemctl start systemd-zram-setup@zram0.service",
        ],
      },
      {
        name: "CPU Microcode", flag: "--microcode", checked: true,
        about: "Installs intel-ucode or amd-ucode for your CPU, only when the mkinitcpio 'microcode' hook is already in HOOKS (the default on new installs). Otherwise it skips and never touches the boot loader.",
        plan: [["Install", "intel-ucode"], ["Run", "rebuild the initramfs (mkinitcpio -P)"]],
        run: ["sudo pacman -S --needed intel-ucode", "sudo mkinitcpio -P"],
      },
    ],
  },
  {
    name: "Desktop",
    features: [
      {
        name: "Install Nerd Fonts", flag: "--fonts", checked: true,
        about: "Ten Nerd Fonts to pick from, JetBrains Mono to Iosevka, with the icons your prompt needs.",
        plan: [["Install", "ttf-jetbrains-mono-nerd, ttf-firacode-nerd"]],
        run: ["sudo pacman -S --needed ttf-jetbrains-mono-nerd ttf-firacode-nerd"],
      },
      {
        name: "Base Fonts (Noto)", flag: "--base-fonts", checked: true,
        about: "Fonts covering every language and emoji, so text no longer shows as empty boxes.",
        plan: [["Install", "noto-fonts, noto-fonts-cjk, noto-fonts-emoji"]],
        run: ["sudo pacman -S --needed noto-fonts noto-fonts-cjk noto-fonts-emoji"],
      },
      {
        name: "Change Shell", flag: "--shell", checked: true,
        about: "Switches you to Zsh, Fish, Nushell and others, with an optional Starship prompt.",
        plan: [
          ["Install", "zsh, zsh-completions, starship, zsh-autosuggestions, zsh-syntax-highlighting"],
          ["Change", "your login shell to /usr/bin/zsh"],
          ["Edit", "~/.zshrc"],
        ],
        run: [
          "sudo pacman -S --needed zsh zsh-completions starship zsh-autosuggestions zsh-syntax-highlighting",
          "chsh -s /usr/bin/zsh",
        ],
      },
      {
        name: "Console Tools", flag: "--console", checked: false,
        about: "Pick from Bash completion, tmux and locate (fast file search, index refreshed daily).",
        plan: [["Install", "bash-completion, tmux, plocate"], ["Enable", "plocate-updatedb.timer (daily file index)"]],
        run: [
          "sudo pacman -S --needed bash-completion tmux plocate",
          "sudo systemctl enable --now plocate-updatedb.timer",
          "sudo updatedb",
        ],
      },
      {
        name: "Flatpak + Flathub", flag: "--flatpak", checked: true,
        about: "Installs Flatpak and adds the Flathub app store.",
        plan: [["Install", "flatpak"], ["Add", "Flathub app store (flathub.org)"]],
        run: [
          "sudo pacman -S --needed flatpak",
          "sudo flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo",
        ],
      },
      {
        name: "Common Apps", flag: "--apps", checked: false,
        about: "Firefox, Chromium, VLC, LibreOffice, GIMP, OBS, Discord, Telegram and more, ticked from one list.",
        plan: [["Install", "firefox, vlc, libreoffice-fresh, obs-studio"]],
        run: ["sudo pacman -S --needed firefox vlc libreoffice-fresh obs-studio"],
      },
      {
        name: "DaVinci Resolve (AUR)", flag: "--davinci", checked: true,
        about: "Builds the free or Studio edition with your AUR helper, plus the GPU compute support it needs to start.",
        plan: [["Install", "rocm-opencl-runtime"], ["Build", "davinci-resolve from the AUR with yay (~3 GB download, ~12 GB free while building)"]],
        run: ["sudo pacman -S --needed rocm-opencl-runtime", "yay -S davinci-resolve"],
      },
    ],
  },
  {
    name: "Development",
    features: [
      {
        name: "Language Installer", flag: "--languages", checked: false,
        about: "Node.js, Go, Python, Java, Rust, PHP, C/C++, Ruby, Elixir, Zig, Lua and .NET, ticked from one list.",
        plan: [["Install", "nodejs, npm, python, python-pip, python-virtualenv, rust"]],
        run: ["sudo pacman -S --needed nodejs npm python python-pip python-virtualenv rust"],
      },
      {
        name: "Docker Setup", flag: "--docker", checked: true,
        about: "Installs Docker with Compose and Buildx. It warns that the docker group is root-equivalent before adding you to it.",
        plan: [["Install", "docker, docker-compose, docker-buildx"], ["Enable", "docker.service"]],
        run: ["sudo pacman -S --needed docker docker-compose docker-buildx", "sudo systemctl enable --now docker"],
      },
      {
        name: "Git Setup", flag: "--git", checked: true,
        about: "Sets your Git name and email, and can make an ed25519 SSH key for GitHub or GitLab.",
        plan: [["Install", "git, openssh"], ["Set", "your global git name and email (~/.gitconfig)"]],
        run: [
          "sudo pacman -S --needed git openssh",
          "git config --global user.name Ada",
          "git config --global user.email ada@example.org",
          "ssh-keygen -t ed25519 -C ada@example.org -f ~/.ssh/id_ed25519",
        ],
      },
      {
        name: "Virtualization (QEMU/KVM)", flag: "--virtualization", checked: true,
        about: "QEMU/KVM with virt-manager and UEFI firmware, ready for Windows or Linux virtual machines.",
        plan: [
          ["Install", "qemu-desktop, libvirt, virt-manager, dnsmasq, iptables, edk2-ovmf, swtpm"],
          ["Enable", "libvirtd.service, the default VM network"],
          ["Add you", "to the libvirt group"],
        ],
        run: [
          "sudo pacman -S --needed qemu-desktop libvirt virt-manager dnsmasq iptables edk2-ovmf swtpm",
          "sudo systemctl enable --now libvirtd.service",
          "sudo usermod -aG libvirt ada",
          "sudo virsh net-autostart default",
        ],
      },
    ],
  },
  {
    name: "Maintenance",
    features: [
      {
        name: "System Update", flag: "--update", checked: false,
        about: "Updates official packages, AUR packages and Flatpak apps in one go.",
        plan: [["Run", "full system upgrade (pacman -Syu), AUR update with yay, Flatpak update"]],
        run: ["sudo pacman -Syu", "yay -Sua", "flatpak update"],
      },
      {
        name: "System Maintenance", flag: "--maintenance", checked: false,
        about: "Removes orphaned packages, trims the package cache and old logs, and lists failed services.",
        plan: [["Run", "remove packages nothing depends on (pacman -Rns), keep the last 3 versions, drop the cache of removed ones, delete journal logs older than 2 weeks, show failed services and this boot's errors"]],
        run: [
          "sudo pacman -Rns gtk2 python-wheel",
          "sudo paccache -r",
          "sudo paccache -ruk0",
          "sudo journalctl --vacuum-time=2weeks",
        ],
      },
    ],
  },
];
