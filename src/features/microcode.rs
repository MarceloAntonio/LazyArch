use std::fs;

use crate::system::{is_installed, pacman_install, sudo};
use crate::ui;

const MKINITCPIO_CONF: &str = "/etc/mkinitcpio.conf";

pub fn done() -> bool {
    is_installed(&["intel-ucode"]) || is_installed(&["amd-ucode"])
}

pub fn run() {
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let Some(package) = cpu_package(&cpuinfo) else {
        ui::warn("Could not tell if this CPU is Intel or AMD, so no microcode was installed.");
        return;
    };

    // With the microcode hook, the update lives inside the initramfs and the boot loader
    // config stays as it is. Without it, the boot loader would need editing: we skip that.
    let conf = fs::read_to_string(MKINITCPIO_CONF).unwrap_or_default();
    if !has_microcode_hook(&conf) {
        ui::warn(&format!("The 'microcode' hook is not in HOOKS in {MKINITCPIO_CONF} (or mkinitcpio is not used)."));
        println!("  Skipped, so your boot setup is not touched. See https://wiki.archlinux.org/title/Microcode");
        return;
    }

    if !ui::confirm_plan(&[("Install", &[package]), ("Run", &["rebuild the initramfs (mkinitcpio -P)"])]) {
        return;
    }

    pacman_install(&[package]);
    ui::info("Rebuilding the initramfs...");
    sudo(&["mkinitcpio", "-P"]);
    ui::success("Microcode installed! It loads on the next boot.");
}

fn cpu_package(cpuinfo: &str) -> Option<&'static str> {
    let vendor = cpuinfo.lines().find(|l| l.starts_with("vendor_id"))?.split(':').nth(1)?.trim();
    match vendor {
        "GenuineIntel" => Some("intel-ucode"),
        "AuthenticAMD" => Some("amd-ucode"),
        _ => None,
    }
}

/// True if the active (uncommented) HOOKS line lists the microcode hook.
fn has_microcode_hook(conf: &str) -> bool {
    conf.lines().map(str::trim).rfind(|l| l.starts_with("HOOKS=")).is_some_and(|l| {
        l.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_').any(|w| w == "microcode")
    })
}

#[cfg(test)]
mod tests {
    use super::{cpu_package, has_microcode_hook};

    #[test]
    fn cpu_package_by_vendor() {
        assert_eq!(cpu_package("processor\t: 0\nvendor_id\t: GenuineIntel\n"), Some("intel-ucode"));
        assert_eq!(cpu_package("processor\t: 0\nvendor_id\t: AuthenticAMD\n"), Some("amd-ucode"));
        assert_eq!(cpu_package("processor\t: 0\nvendor_id\t: HygonGenuine\n"), None);
        assert_eq!(cpu_package(""), None);
    }

    #[test]
    fn microcode_hook_only_when_active() {
        let with = "HOOKS=(base systemd autodetect microcode modconf kms keyboard block filesystems fsck)";
        let without = "HOOKS=(base udev autodetect modconf block filesystems keyboard fsck)";
        assert!(has_microcode_hook(with));
        assert!(!has_microcode_hook(without));
        assert!(!has_microcode_hook(&format!("#{with}\n{without}")));
        assert!(has_microcode_hook(&format!("# HOOKS=(base)\n{with}")));
        // The last HOOKS= wins, as when mkinitcpio sources the file.
        assert!(!has_microcode_hook(&format!("{with}\n{without}")));
        assert!(!has_microcode_hook(""));
    }
}
