use crate::system::{is_enabled, is_installed, pacman_install, sudo};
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

    // Bluetooth headphones play through PipeWire's PulseAudio layer.
    let pipewire = is_installed(&["pipewire"]);
    if pipewire {
        packages.push("pipewire-pulse");
    }

    if !ui::confirm_plan(&[("Install", &packages), ("Enable", &["bluetooth.service"])]) {
        return;
    }

    pacman_install(&packages);
    sudo(&["systemctl", "enable", "--now", "bluetooth"]);

    ui::success("Bluetooth installed!");
    if !pipewire {
        println!("  Tip: for Bluetooth headphones, run Hardware > Audio (PipeWire) too.");
    }
}
