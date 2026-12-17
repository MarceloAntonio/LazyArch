use std::os::unix::fs::MetadataExt;
use std::process::exit;

use dialoguer::Confirm;

mod features;
mod menu;
mod system;
mod ui;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    ui::restore_cursor_on_ctrl_c();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // --dry-run works with the menu and with any feature flag, in any position.
    if let Some(i) = args.iter().position(|a| a == "--dry-run") {
        args.remove(i);
        system::set_dry_run();
    }
    if args.len() > 1 {
        ui::error(&format!("One option at a time, got: {}", args.join(" ")));
        println!("Run 'lazy-arch --help' for usage.");
        exit(1);
    }
    let arg = args.first().cloned();

    match arg.as_deref() {
        Some("-v" | "--version") => return println!("lazy-arch {VERSION}"),
        Some("-h" | "--help") => return menu::print_help(),
        _ => {}
    }

    // Checked before any feature flag runs, not just the menu.
    // Arch only. EndeavourOS stays close enough to try, other derivatives
    // (Manjaro, CachyOS...) ship their own repos, kernels and drivers.
    match system::distro().as_str() {
        "arch" => {}
        "endeavouros" => {
            ui::warn("LazyArch is made for Arch Linux. EndeavourOS is not tested, use it at your own risk.");
            let go = Confirm::with_theme(&ui::theme())
                .with_prompt("Continue anyway?")
                .default(false)
                .interact()
                .unwrap_or(false);
            if !go {
                exit(1);
            }
        }
        other => {
            ui::error(&format!("LazyArch only supports Arch Linux (this system is '{other}')."));
            exit(1);
        }
    }
    if std::fs::metadata("/proc/self").is_ok_and(|m| m.uid() == 0) {
        ui::error("Don't run LazyArch as root or with sudo, it asks for sudo when needed.");
        exit(1);
    }

    system::start_log();
    if system::dry_run() {
        ui::info("Dry run: nothing will be installed or changed, LazyArch only shows the commands.");
    }

    match arg.as_deref() {
        // The menu draws the banner itself, on a clean screen.
        None => menu::main_menu(),
        Some("--first-setup") => menu::first_setup(),
        Some(flag) => match menu::FEATURES.iter().find(|f| f.flag == flag) {
            Some(f) => {
                f.run_checked();
            }
            None => {
                ui::error(&format!("Unknown option: {flag}"));
                println!("Run 'lazy-arch --help' for usage.");
                exit(1);
            }
        },
    }
}
