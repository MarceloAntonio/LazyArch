use colored::Colorize;
use dialoguer::{Confirm, MultiSelect};

use crate::system::is_installed;

pub fn banner() {
    let art = r#"
  _                       _             _     
 | |    __ _ _____   _   / \   _ __ ___| |__  
 | |   / _` |_  / | | | / _ \ | '__/ __| '_ \ 
 | |__| (_| |/ /| |_| |/ ___ \| | | (__| | | |
 |_____\__,_/___|\__, /_/   \_\_|  \___|_| |_|
                  |___/                         
"#;
    println!("{}", art.bold().cyan());
    println!("  {} {}\n", "v".dimmed(), crate::VERSION.dimmed());
}

pub fn success(msg: &str) {
    if crate::system::dry_run() {
        return println!("{} {}", "[dry-run] would end with:".dimmed(), msg);
    }
    println!("{} {}", "✓".green().bold(), msg);
}

pub fn info(msg: &str) {
    println!("{} {}", "==>".blue().bold(), msg);
}

pub fn warn(msg: &str) {
    println!("{} {}", "⚠".yellow().bold(), msg);
}

pub fn error(msg: &str) {
    eprintln!("{} {}", "✗".red().bold(), msg);
}

/// Shows what a feature is about to do and asks before doing it. Empty rows are skipped.
pub fn confirm_plan(steps: &[(&str, &[&str])]) -> bool {
    println!("\n{}", "This will:".bold());
    for (label, items) in steps.iter().filter(|(_, items)| !items.is_empty()) {
        println!("  {:<10}{}", format!("{label}:"), items.join(", "));
    }
    Confirm::new().with_prompt("Continue?").default(true).interact().or_quit()
}

/// Multi-select over (name, packages). Installed entries start checked and labeled,
/// unchecking one never removes it. Returns the packages of every checked entry.
pub fn pick_packages(prompt: &str, items: &[(&str, &[&'static str])]) -> Vec<&'static str> {
    let installed: Vec<bool> = items.iter().map(|(_, packages)| is_installed(packages)).collect();
    let names: Vec<String> = items
        .iter()
        .zip(&installed)
        .map(|((name, _), &inst)| if inst { format!("{name} (installed)") } else { name.to_string() })
        .collect();

    let selected = MultiSelect::new().with_prompt(prompt).items(&names).defaults(&installed).interact().or_quit();

    if selected.is_empty() {
        println!("Nothing selected, skipping...");
    }

    selected.iter().flat_map(|&idx| items[idx].1.iter().copied()).collect()
}

/// Prompt results: Ctrl+C or a closed terminal quits cleanly instead of panicking.
pub trait OrQuit<T> {
    fn or_quit(self) -> T;
}

impl<T> OrQuit<T> for dialoguer::Result<T> {
    fn or_quit(self) -> T {
        self.unwrap_or_else(|_| {
            // dialoguer hides the cursor while a prompt is open.
            let _ = dialoguer::console::Term::stdout().show_cursor();
            println!("\nCancelled.");
            std::process::exit(130);
        })
    }
}

/// dialoguer turns Ctrl+C into SIGINT while a prompt has the cursor hidden,
/// which would leave the user's terminal without a cursor.
pub fn restore_cursor_on_ctrl_c() {
    extern "C" fn on_sigint(_: libc::c_int) {
        let msg = b"\x1b[?25h\nCancelled.\n";
        // Only async-signal-safe calls in here.
        unsafe {
            libc::write(1, msg.as_ptr().cast(), msg.len());
            libc::_exit(130);
        }
    }
    unsafe {
        libc::signal(libc::SIGINT, on_sigint as *const () as libc::sighandler_t);
    }
}
