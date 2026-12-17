use crate::system::{self, pacman_install};
use crate::ui::{self, OrQuit};
use dialoguer::Select;
use std::fs;
use std::path::Path;

const HELPERS: [&str; 2] = ["yay", "paru"];

fn is_installed(helper: &str) -> bool {
    Path::new("/usr/bin").join(helper).exists()
}

pub fn installed_helper() -> Option<&'static str> {
    HELPERS.into_iter().find(|h| is_installed(h))
}

pub fn done() -> bool {
    installed_helper().is_some()
}

pub fn run() {
    let idx = Select::with_theme(&ui::theme())
        .report(false)
        .with_prompt("Select an AUR helper")
        .items(&HELPERS)
        .default(0)
        .interact()
        .or_quit();

    let helper = HELPERS[idx];

    if is_installed(helper) {
        ui::info(&format!("{helper} already installed, skipping..."));
        return;
    }

    let build = format!("{helper} from aur.archlinux.org (makepkg, then installs it with pacman)");
    if !ui::confirm_plan(&[("Install", &["base-devel", "git"]), ("Build", &[&build])]) {
        return;
    }

    ui::info("Installing dependencies...");
    pacman_install(&["base-devel", "git"]);

    // Under $HOME, not /tmp: another user could pre-create a /tmp dir and swap the
    // PKGBUILD before `makepkg -si` installs it as root.
    let home = std::env::var("HOME").expect("HOME not set");
    let build_dir = Path::new(&home).join(".cache/lazyarch").join(helper);
    let build_dir_str = build_dir.to_string_lossy();
    // A leftover dir from a failed run would make `git clone` fail.
    if !system::dry_run() {
        let _ = fs::remove_dir_all(&build_dir);
    }
    if let Some(parent) = build_dir.parent() {
        fs::create_dir_all(parent).expect("Failed to create build directory");
    }

    ui::info(&format!("Cloning {helper}..."));
    system::run("git", &["clone", &format!("https://aur.archlinux.org/{helper}.git"), &build_dir_str]);

    ui::info(&format!("Building and installing {helper}..."));
    system::run("makepkg", &["-si", "-D", &build_dir_str]);

    if !system::dry_run() {
        let _ = fs::remove_dir_all(&build_dir);
    }
    ui::success(&format!("{helper} installed!"));
}
