use crate::features::aur;
use crate::system::{self, is_installed, sudo};
use crate::ui;

pub fn run() {
    let helper = aur::installed_helper();
    let aur_step = helper.map(|h| format!("AUR update with {h}"));
    let flatpak = is_installed(&["flatpak"]);
    let mut steps = vec!["full system upgrade (pacman -Syu)"];
    steps.extend(aur_step.as_deref());
    if flatpak {
        steps.push("Flatpak update");
    }
    if !ui::confirm_plan(&[("Run", &steps)]) {
        return;
    }

    ui::info("Updating official packages...");
    sudo(&["pacman", "-Syu"]);

    if let Some(helper) = helper {
        ui::info(&format!("Updating AUR packages with {helper}..."));
        system::run(helper, &["-Sua"]);
    }

    if flatpak {
        ui::info("Updating Flatpak apps...");
        system::run("flatpak", &["update"]);
    }

    ui::success("System up to date!");
}
