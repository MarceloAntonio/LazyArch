use crate::system::{is_enabled, pacman_install, sudo};
use crate::ui;

pub fn done() -> bool {
    is_enabled("ufw.service")
}

pub fn run() {
    if is_enabled("firewalld.service") {
        ui::warn("firewalld is already enabled. Running two firewalls conflicts, so ufw was not set up.");
        return;
    }

    // Without this rule, someone using this machine over SSH would lock themselves out.
    let ssh = is_enabled("sshd.service");
    let ssh_rule: &[&str] = if ssh { &["allow SSH (rate-limited)"] } else { &[] };
    if !ui::confirm_plan(&[
        ("Install", &["ufw"]),
        ("Set", &["block incoming connections, allow outgoing"]),
        ("Set", ssh_rule),
        ("Enable", &["ufw.service"]),
    ]) {
        return;
    }

    pacman_install(&["ufw"]);
    ui::info("Setting up the firewall...");
    sudo(&["ufw", "default", "deny", "incoming"]);
    sudo(&["ufw", "default", "allow", "outgoing"]);
    if ssh {
        sudo(&["ufw", "limit", "ssh"]);
    }
    sudo(&["ufw", "enable"]);
    sudo(&["systemctl", "enable", "--now", "ufw.service"]);

    ui::success("Firewall enabled! Incoming connections are blocked.");
    ui::warn("Apps that receive connections (KDE Connect, Steam Remote Play, LAN sharing) need a rule:");
    println!("  e.g. sudo ufw allow 1714:1764/udp && sudo ufw allow 1714:1764/tcp  (KDE Connect)");
}
