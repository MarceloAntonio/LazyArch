use crate::system::{is_enabled, pacman_install, sudo};
use crate::ui::{self, OrQuit};
use dialoguer::Select;
use std::fs;

fn has_battery() -> bool {
    fs::read_dir("/sys/class/power_supply")
        .is_ok_and(|dir| dir.flatten().any(|e| e.file_name().to_string_lossy().starts_with("BAT")))
}

// (menu label, package, service, units to mask). They conflict, so only one is installed.
#[rustfmt::skip]
const MANAGERS: [(&str, &str, &str, &[&str]); 2] = [
    ("power-profiles-daemon (simple, power modes in GNOME/KDE settings)", "power-profiles-daemon", "power-profiles-daemon.service", &[]),
    // TLP manages radios itself; systemd-rfkill would fight it (per TLP docs).
    ("TLP (advanced, more battery life, tweak in /etc/tlp.conf)",        "tlp",                   "tlp.service",                   &["systemd-rfkill.service", "systemd-rfkill.socket"]),
];

pub fn done() -> bool {
    MANAGERS.iter().any(|(_, _, unit, _)| is_enabled(unit))
}

pub fn run() {
    if !has_battery() {
        ui::warn("No battery found, power management is meant for laptops. Skipping.");
        return;
    }

    let labels: Vec<&str> = MANAGERS.iter().map(|(label, _, _, _)| *label).collect();
    let choice = Select::with_theme(&ui::theme())
        .report(false)
        .with_prompt("Select a power manager (they conflict, pick one)")
        .items(&labels)
        .default(0)
        .interact()
        .or_quit();

    let (_, package, unit, mask) = MANAGERS[choice];
    if !ui::confirm_plan(&[("Install", &[package]), ("Enable", &[unit]), ("Mask", mask)]) {
        return;
    }

    pacman_install(&[package]);
    sudo(&["systemctl", "enable", "--now", unit]);
    if !mask.is_empty() {
        sudo(&[&["systemctl", "mask"], mask].concat());
    }

    ui::success("Power management enabled!");
}
