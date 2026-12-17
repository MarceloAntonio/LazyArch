use crate::system::{self, is_enabled, pacman_install, sudo};
use crate::ui::{self, OrQuit};
use dialoguer::MultiSelect;

fn remove_orphans() {
    ui::info("Checking for orphaned packages...");

    let orphans = system::stdout("pacman", &["-Qtdq"]);
    let orphan_list: Vec<&str> = orphans.lines().collect();

    if orphan_list.is_empty() {
        ui::success("No orphaned packages found!");
        return;
    }

    ui::info(&format!("Found {} orphan(s): {}", orphan_list.len(), orphan_list.join(", ")));

    sudo(&[&["pacman", "-Rns"], orphan_list.as_slice()].concat());

    ui::success("Orphaned packages removed!");
}

fn clean_pacman_cache() {
    pacman_install(&["pacman-contrib"]);

    ui::info("Cleaning package cache (keeping last 3 versions)...");
    sudo(&["paccache", "-r"]);

    ui::info("Removing cache of uninstalled packages...");
    sudo(&["paccache", "-ruk0"]);

    ui::success("Pacman cache cleaned!");
}

fn enable_auto_cache_cleanup() {
    pacman_install(&["pacman-contrib"]);
    ui::info("Enabling weekly cache cleanup (keeps the last 3 versions)...");
    sudo(&["systemctl", "enable", "--now", "paccache.timer"]);
    ui::success("Pacman cache will be cleaned automatically every week!");
}

fn clean_journal_logs() {
    ui::info("Current journal disk usage:");
    print!("{}", system::stdout("journalctl", &["--disk-usage"]));

    ui::info("Cleaning logs older than 2 weeks...");
    sudo(&["journalctl", "--vacuum-time=2weeks"]);

    ui::success("Journal logs cleaned!");
}

/// Read-only, so it also runs in --dry-run and never asks to continue.
fn check_failed_services() {
    ui::info("Failed systemd services:");
    print!("{}", system::stdout("systemctl", &["--failed", "--no-pager"]));

    println!();
    ui::info("Recent critical errors (current boot):");
    let errors = system::stdout("journalctl", &["-p", "3", "-b", "--no-pager", "-q"]);
    println!("{}", if errors.trim().is_empty() { "  none" } else { errors.as_str() });
}

const WEEKLY: &str = "Clean Pacman Cache Weekly (automatic)";

// (menu name, what it does for the plan, task)
#[rustfmt::skip]
const TASKS: [(&str, &str, fn()); 5] = [
    ("Remove Orphaned Packages",       "remove packages nothing depends on (pacman -Rns)",         remove_orphans),
    ("Clean Pacman Cache",             "keep the last 3 versions, drop the cache of removed ones", clean_pacman_cache),
    ("Clean Systemd Journal Logs",     "delete journal logs older than 2 weeks",                   clean_journal_logs),
    ("Check Failed Services & Errors", "show failed services and this boot's errors",              check_failed_services),
    (WEEKLY,                           "enable paccache.timer (weekly cache cleanup)",             enable_auto_cache_cleanup),
];

pub fn run() {
    let names: Vec<&str> = TASKS.iter().map(|(name, _, _)| *name).collect();
    let defaults: Vec<bool> = names.iter().map(|n| *n != WEEKLY || !is_enabled("paccache.timer")).collect();

    let selected = MultiSelect::with_theme(&ui::theme())
        .report(false)
        .with_prompt("Select maintenance tasks to run")
        .items(&names)
        .defaults(&defaults)
        .interact()
        .or_quit();

    if selected.is_empty() {
        println!("Nothing selected, skipping...");
        return;
    }

    let plan: Vec<&str> = selected.iter().map(|&i| TASKS[i].1).collect();
    if !ui::confirm_plan(&[("Run", &plan)]) {
        return;
    }

    for &i in &selected {
        (TASKS[i].2)();
    }

    ui::success("Maintenance complete!");
}
