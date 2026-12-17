use crate::system::{self, is_enabled, pacman_install, succeeds, sudo, user};
use crate::ui;
use std::fs;

const PACKAGES: [&str; 7] = ["qemu-desktop", "libvirt", "virt-manager", "dnsmasq", "iptables", "edk2-ovmf", "swtpm"];

pub fn done() -> bool {
    is_enabled("libvirtd.service")
}

pub fn run() {
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    if !cpuinfo.contains(" vmx") && !cpuinfo.contains(" svm") {
        ui::warn("CPU virtualization (Intel VT-x / AMD-V) is off or unsupported. Enable it in your BIOS/UEFI first.");
        return;
    }

    if !ui::confirm_plan(&[
        ("Install", &PACKAGES),
        ("Enable", &["libvirtd.service", "the default VM network"]),
        ("Add you", &["to the libvirt group"]),
    ]) {
        return;
    }

    ui::info("Installing QEMU/KVM + virt-manager...");
    pacman_install(&PACKAGES);
    sudo(&["systemctl", "enable", "--now", "libvirtd.service"]);

    sudo(&["usermod", "-aG", "libvirt", &user()]);

    // Default NAT network, so VMs get internet. net-start fails if it's already running, that's fine.
    sudo(&["virsh", "net-autostart", "default"]);
    if !system::dry_run() {
        let started = succeeds("sudo", &["virsh", "net-start", "default"]);
        system::log(&format!(
            "virsh net-start default: {}",
            if started { "started" } else { "already running or failed" }
        ));
    }

    ui::success("Virtualization ready! Log out and back in, then open 'Virtual Machine Manager'.");
}
