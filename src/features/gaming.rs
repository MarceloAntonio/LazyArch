use crate::system::{backup, detect_gpus, is_installed, pacman_install, sudo};
use crate::ui::{self, OrQuit};
use dialoguer::MultiSelect;

const PACMAN_CONF: &str = "/etc/pacman.conf";

// Aligned by hand, keep it a table.
#[rustfmt::skip]
const EXTRAS: [(&str, &[&str]); 4] = [
    ("Steam",                            &["steam"]),
    ("Wine + Winetricks + Lutris",       &["wine", "winetricks", "lutris"]),
    ("Gamemode (performance optimizer)", &["gamemode", "lib32-gamemode"]),
    ("MangoHud (FPS overlay)",           &["mangohud", "lib32-mangohud"]),
];

fn multilib_enabled() -> bool {
    std::fs::read_to_string(PACMAN_CONF).is_ok_and(|c| c.lines().any(|l| l == "[multilib]"))
}

/// Multilib on and at least one gaming extra installed.
pub fn done() -> bool {
    multilib_enabled() && EXTRAS.iter().any(|(_, packages)| is_installed(packages))
}

fn enable_multilib() {
    if multilib_enabled() {
        ui::info("Multilib already enabled, skipping...");
        return;
    }

    backup(PACMAN_CONF);
    ui::info("Enabling multilib...");
    // Uncomment [multilib] and the Include line right below it.
    sudo(&["sed", "-i", "-e", "s/^#\\[multilib\\]/[multilib]/", "-e", "/^\\[multilib\\]/{n;s/^#//}", PACMAN_CONF]);
    sudo(&["pacman", "-Syu"]);

    ui::success("Multilib enabled!");
}

/// Kernels from the official repos and their headers package.
const KERNELS: [(&str, &str); 4] = [
    ("linux", "linux-headers"),
    ("linux-lts", "linux-lts-headers"),
    ("linux-zen", "linux-zen-headers"),
    ("linux-hardened", "linux-hardened-headers"),
];

/// nvidia-open is built for the stock `linux` kernel only. Any other kernel needs
/// the DKMS module, which compiles against the headers of every installed kernel.
fn nvidia_module(installed: &[&str]) -> Vec<&'static str> {
    if installed == ["linux"] {
        return vec!["nvidia-open"];
    }
    let mut packages = vec!["nvidia-open-dkms"];
    packages.extend(KERNELS.iter().filter(|(k, _)| installed.contains(k)).map(|(_, headers)| *headers));
    packages
}

/// Driver packages for every GPU found, so hybrid laptops get both.
fn gpu_drivers() -> Vec<&'static str> {
    ui::info("Detecting GPU...");
    let gpus = detect_gpus();

    let mut packages = vec![];
    if gpus.intel {
        println!("  🔵 Intel GPU detected");
        packages.extend(["mesa", "vulkan-intel", "lib32-mesa", "lib32-vulkan-intel"]);
    }
    if gpus.amd {
        println!("  🔴 AMD GPU detected");
        packages.extend(["xf86-video-amdgpu", "mesa", "vulkan-radeon", "lib32-mesa", "lib32-vulkan-radeon"]);
    }
    if gpus.nvidia_legacy {
        println!("  🟢 NVIDIA GPU detected");
        // nvidia-open on a pre-Turing card boots to a black screen, so skip the driver.
        ui::warn("Your NVIDIA card is older than the GTX 16xx series, which the official driver no longer supports.");
        println!("  Skipping the NVIDIA driver. See https://wiki.archlinux.org/title/NVIDIA for legacy options.");
    } else if gpus.nvidia {
        println!("  🟢 NVIDIA GPU detected");
        let installed: Vec<&str> = KERNELS.iter().map(|(k, _)| *k).filter(|k| is_installed(&[k])).collect();
        packages.extend(nvidia_module(&installed));
        packages.extend(["nvidia-utils", "nvidia-settings", "lib32-nvidia-utils"]);
    }

    if packages.is_empty() {
        ui::warn("Could not detect GPU. Install drivers manually.");
    }

    packages.sort_unstable();
    packages.dedup();
    packages
}

pub fn run() {
    println!("\n🎮 Gaming Setup\n");

    let mut packages = gpu_drivers();

    let names: Vec<&str> = EXTRAS.iter().map(|(name, _)| *name).collect();

    let selected = MultiSelect::with_theme(&ui::theme())
        .report(false)
        .with_prompt("Select what you want to install")
        .items(&names)
        .defaults(&[true; 4])
        .interact()
        .or_quit();

    for &idx in &selected {
        packages.extend(EXTRAS[idx].1);
    }

    if packages.is_empty() {
        println!("Nothing to install, skipping...");
        return;
    }

    let multilib: &[&str] =
        if multilib_enabled() { &[] } else { &["/etc/pacman.conf (turn on multilib for 32-bit games)"] };
    let upgrade: &[&str] = if multilib_enabled() { &[] } else { &["full system upgrade (pacman -Syu)"] };
    if !ui::confirm_plan(&[("Edit", multilib), ("Run", upgrade), ("Install", &packages)]) {
        return;
    }

    // Multilib first: the lib32-* driver packages live there.
    enable_multilib();
    pacman_install(&packages);
    ui::success("Gaming setup complete!");

    if selected.contains(&0) {
        println!("  Tip: Enable Proton in Steam > Settings > Compatibility.");
    }
}

#[cfg(test)]
mod tests {
    use super::nvidia_module;

    #[test]
    fn nvidia_module_matches_kernels() {
        assert_eq!(nvidia_module(&["linux"]), ["nvidia-open"]);
        assert_eq!(nvidia_module(&["linux-lts"]), ["nvidia-open-dkms", "linux-lts-headers"]);
        assert_eq!(nvidia_module(&["linux", "linux-zen"]), ["nvidia-open-dkms", "linux-headers", "linux-zen-headers"]);
    }
}
