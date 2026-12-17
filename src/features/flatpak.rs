use crate::system::{pacman_install, stdout, sudo};
use crate::ui;

pub fn done() -> bool {
    stdout("flatpak", &["remotes", "--columns=name"]).lines().any(|l| l.trim() == "flathub")
}

pub fn run() {
    if !ui::confirm_plan(&[("Install", &["flatpak"]), ("Add", &["Flathub app store (flathub.org)"])]) {
        return;
    }

    pacman_install(&["flatpak"]);

    ui::info("Adding Flathub...");
    sudo(&["flatpak", "remote-add", "--if-not-exists", "flathub", "https://dl.flathub.org/repo/flathub.flatpakrepo"]);

    ui::success("Flatpak ready! Log out and back in so Flatpak apps show up in your app menu.");
}
