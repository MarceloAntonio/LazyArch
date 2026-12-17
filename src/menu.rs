use colored::Colorize;
use dialoguer::console::Term;
use dialoguer::{Confirm, MultiSelect, Select};

use crate::features::*;
use crate::ui::{self, OrQuit};

pub struct Feature {
    pub category: &'static str,
    pub flag: &'static str,
    pub name: &'static str,
    pub run: fn(),
    /// Read-only check of the system: true if this is already installed/configured.
    /// None for features without state (package lists, maintenance).
    pub done: Option<fn() -> bool>,
    pub first_setup: bool,
}

impl Feature {
    fn is_done(&self) -> bool {
        self.done.is_some_and(|done| done())
    }

    fn label(&self) -> String {
        if self.is_done() { ui::done_label(self.name) } else { self.name.to_string() }
    }

    /// Asks before redoing something that's already done. True if it ran.
    pub fn run_checked(&self) -> bool {
        let again = !self.is_done()
            || Confirm::with_theme(&ui::theme())
                .with_prompt(format!("{} is already done. Run it again?", self.name))
                .default(false)
                .interact()
                .or_quit();

        if again {
            crate::system::log(&format!("== {}", self.name));
            (self.run)();
        }
        again
    }
}

const BASE: &str = "Base System";
const HARDWARE: &str = "Hardware";
const DESKTOP: &str = "Desktop";
const DEV: &str = "Development";
const MAINTENANCE: &str = "Maintenance";

/// Submenu order in the main menu.
const CATEGORIES: [&str; 5] = [BASE, HARDWARE, DESKTOP, DEV, MAINTENANCE];

// Single source of truth: menu, CLI flags, --help and First Setup all come from here.
#[rustfmt::skip]
pub const FEATURES: &[Feature] = &[
    Feature { category: BASE,        flag: "--pacman",      name: "Pacman Configuration",     run: pacman_config::run, done: Some(pacman_config::done),  first_setup: true },
    Feature { category: BASE,        flag: "--mirrors",     name: "Update Mirrors",           run: mirrors::run,       done: Some(mirrors::done),        first_setup: true },
    Feature { category: BASE,        flag: "--aur",         name: "Install AUR Helper",       run: aur::run,           done: Some(aur::done),            first_setup: true },
    Feature { category: BASE,        flag: "--time-sync",   name: "Time Sync (NTP)",          run: time_sync::run,     done: Some(time_sync::done),      first_setup: true },
    Feature { category: BASE,        flag: "--firewall",    name: "Firewall (ufw)",           run: firewall::run,      done: Some(firewall::done),       first_setup: false },
    Feature { category: HARDWARE,    flag: "--gaming",      name: "GPU Drivers/Gaming Setup", run: gaming::run,        done: Some(gaming::done),         first_setup: true },
    Feature { category: HARDWARE,    flag: "--audio",       name: "Audio (PipeWire)",         run: audio::run,         done: Some(audio::done),          first_setup: true },
    Feature { category: HARDWARE,    flag: "--bluetooth",   name: "Bluetooth Setup",          run: bluetooth::run,     done: Some(bluetooth::done),      first_setup: true },
    Feature { category: HARDWARE,    flag: "--ssd",         name: "SSD Trim Activation",      run: ssd::run,           done: Some(ssd::done),            first_setup: true },
    Feature { category: HARDWARE,    flag: "--printer",     name: "Printer Setup",            run: printer::run,       done: Some(printer::done),        first_setup: false },
    Feature { category: HARDWARE,    flag: "--power",       name: "Laptop Power Management",  run: power::run,         done: Some(power::done),          first_setup: false },
    Feature { category: HARDWARE,    flag: "--zram",        name: "zram (Compressed Swap)",   run: zram::run,          done: Some(zram::done),           first_setup: true },
    Feature { category: HARDWARE,    flag: "--microcode",   name: "CPU Microcode",            run: microcode::run,     done: Some(microcode::done),      first_setup: true },
    Feature { category: DESKTOP,     flag: "--fonts",       name: "Install Nerd Fonts",       run: fonts::run,         done: Some(fonts::done),          first_setup: true },
    Feature { category: DESKTOP,     flag: "--base-fonts",  name: "Base Fonts (Noto)",        run: base_fonts::run,    done: Some(base_fonts::done),     first_setup: true },
    Feature { category: DESKTOP,     flag: "--shell",       name: "Change Shell",             run: shell::run,         done: Some(shell::done),          first_setup: true },
    Feature { category: DESKTOP,     flag: "--console",     name: "Console Tools",            run: console::run,       done: None,                       first_setup: false },
    Feature { category: DESKTOP,     flag: "--flatpak",     name: "Flatpak + Flathub",        run: flatpak::run,       done: Some(flatpak::done),        first_setup: false },
    Feature { category: DESKTOP,     flag: "--apps",        name: "Common Apps",              run: apps::run,          done: None,                       first_setup: false },
    Feature { category: DESKTOP,     flag: "--davinci",     name: "DaVinci Resolve (AUR)",    run: davinci::run,       done: Some(davinci::done),        first_setup: false },
    Feature { category: DEV,         flag: "--languages",   name: "Language Installer",       run: languages::run,     done: None,                       first_setup: false },
    Feature { category: DEV,         flag: "--docker",      name: "Docker Setup",             run: docker::run,        done: Some(docker::done),         first_setup: false },
    Feature { category: DEV,         flag: "--git",         name: "Git Setup",                run: git::run,           done: Some(git::done),            first_setup: true },
    Feature { category: DEV,         flag: "--virtualization", name: "Virtualization (QEMU/KVM)", run: virtualization::run, done: Some(virtualization::done), first_setup: false },
    Feature { category: MAINTENANCE, flag: "--update",      name: "System Update",            run: update::run,        done: None,                       first_setup: false },
    Feature { category: MAINTENANCE, flag: "--maintenance", name: "System Maintenance",       run: maintenance::run,   done: None,                       first_setup: false },
];

pub fn print_help() {
    println!("lazy-arch {} — Automate your Arch Linux setup\n", crate::VERSION);
    println!("Usage: lazy-arch [OPTION]\n");
    println!("Options:");
    println!("  -v, --version       Show version");
    println!("  -h, --help          Show this help");
    println!("  --first-setup       Run the first setup wizard");
    println!("  --dry-run           Show what would run, change nothing (add to any option)");
    for category in CATEGORIES {
        println!("\n{category}:");
        for f in FEATURES.iter().filter(|f| f.category == category) {
            println!("  {:<20}{}", f.flag, f.name);
        }
    }
}

pub fn first_setup() {
    let steps: Vec<&Feature> = FEATURES.iter().filter(|f| f.first_setup).collect();
    let names: Vec<String> = steps.iter().map(|f| f.label()).collect();
    // Already done steps start unchecked, tick them to run again.
    let pending: Vec<bool> = steps.iter().map(|f| !f.is_done()).collect();

    let selected = MultiSelect::with_theme(&ui::theme())
        .with_prompt("Select what to run in First Setup (grey = already done)")
        .report(false)
        .items(&names)
        .defaults(&pending)
        .interact()
        .or_quit();

    if selected.is_empty() {
        println!("Nothing selected, skipping...");
        return;
    }

    println!();
    ui::info("Starting First Setup...\n");

    for idx in selected {
        println!("\n=============================");
        ui::info(steps[idx].name);
        println!("=============================\n");
        crate::system::log(&format!("== {}", steps[idx].name));
        (steps[idx].run)();
    }

    ui::success("First Setup complete! Reboot to apply all changes.");
}

/// "done/total" for a category, counting only features with a real check.
fn progress(category: &str) -> String {
    let checked: Vec<&Feature> = FEATURES.iter().filter(|f| f.category == category && f.done.is_some()).collect();
    if checked.is_empty() {
        return String::new();
    }
    format!("{}/{}", checked.iter().filter(|f| f.is_done()).count(), checked.len())
}

/// Clears the screen and draws the banner, so menus never pile up.
fn redraw() {
    let _ = Term::stdout().clear_screen();
    ui::banner();
}

pub fn main_menu() {
    let width = CATEGORIES.iter().map(|c| c.len()).max().unwrap_or(0);

    loop {
        redraw();
        // Rebuilt every loop so the counts reflect what was just done.
        let mut items = vec!["First Setup".to_string()];
        items.extend(CATEGORIES.iter().map(|c| format!("{c:<width$}  {}", progress(c).dimmed())));
        items.push("Exit".to_string());

        let selection = Select::with_theme(&ui::theme())
            .with_prompt("Select an option (Esc quits)")
            .items(&items)
            .default(0)
            .report(false)
            .interact_opt()
            .or_quit();

        match selection {
            Some(0) => {
                first_setup();
                ui::pause();
            }
            Some(i) if i <= CATEGORIES.len() => category_menu(CATEGORIES[i - 1]),
            _ => return,
        }
    }
}

fn category_menu(category: &str) {
    let features: Vec<&Feature> = FEATURES.iter().filter(|f| f.category == category).collect();
    let mut cursor = 0;

    loop {
        redraw();
        let items: Vec<String> = features.iter().map(|f| f.label()).collect();

        let selection = Select::with_theme(&ui::theme())
            .with_prompt(format!("{category} (Esc goes back)"))
            .items(&items)
            .default(cursor)
            .report(false)
            .interact_opt()
            .or_quit();

        let Some(idx) = selection else { return };
        cursor = idx;
        if features[idx].run_checked() {
            // Keep the feature's output on screen until the user has read it.
            ui::pause();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_feature_is_reachable() {
        for f in FEATURES {
            assert!(CATEGORIES.contains(&f.category), "{} has a category missing from CATEGORIES", f.name);
            assert_eq!(FEATURES.iter().filter(|g| g.flag == f.flag).count(), 1, "duplicate flag {}", f.flag);
        }
    }
}
