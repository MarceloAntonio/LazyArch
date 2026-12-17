use crate::system::{is_enabled, pacman_install, sudo};
use crate::ui::{self, OrQuit};
use dialoguer::Confirm;

pub fn done() -> bool {
    is_enabled("bluetooth")
}

pub fn run() {
    let mut packages = vec!["bluez", "bluez-utils"];

    let gui = Confirm::with_theme(&ui::theme())
        .with_prompt("Install Blueman (GUI manager)?")
        .default(true)
        .interact()
        .or_quit();

    if gui {
        packages.push("blueman");
    }

    let pipewire = Confirm::with_theme(&ui::theme())
        .with_prompt("Are you using PipeWire? (recommended)")
        .default(true)
        .interact()
        .or_quit();

    if pipewire {
        packages.push("pipewire-pulse");
    }

    if !ui::confirm_plan(&[("Install", &packages), ("Enable", &["bluetooth.service"])]) {
        return;
    }

    pacman_install(&packages);
    sudo(&["systemctl", "enable", "--now", "bluetooth"]);

    ui::success("Bluetooth installed!");
}
