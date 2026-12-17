use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio, exit};
use std::sync::atomic::{AtomicBool, Ordering};

use colored::Colorize;
use dialoguer::Confirm;

use crate::ui;

/// The `ID=` of /etc/os-release, e.g. "arch" or "endeavouros". Empty if unknown.
pub fn distro() -> String {
    os_id(&fs::read_to_string("/etc/os-release").unwrap_or_default())
}

fn os_id(os_release: &str) -> String {
    os_release.lines().find_map(|l| l.strip_prefix("ID=")).unwrap_or("").trim_matches('"').to_lowercase()
}

pub fn log_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    Path::new(&home).join(".cache/lazyarch/lazyarch.log")
}

/// Keeps the previous run as lazyarch.log.1 and starts a new log with what a bug report needs.
pub fn start_log() {
    let path = log_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::rename(&path, path.with_extension("log.1"));

    let date = stdout("date", &["-Is"]);
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    log(&format!("lazy-arch {} on {}, kernel {}, {}", crate::VERSION, distro(), kernel.trim(), date.trim()));
}

/// Appends one line to the log. A log that can't be written never stops the program.
pub fn log(line: &str) {
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = writeln!(file, "{line}");
    }
}

static DRY_RUN: AtomicBool = AtomicBool::new(false);

pub fn set_dry_run() {
    DRY_RUN.store(true, Ordering::Relaxed);
}

/// With --dry-run, actions only print what they would do. Checks and reads still run.
pub fn dry_run() -> bool {
    DRY_RUN.load(Ordering::Relaxed)
}

/// Runs a command. On failure, asks whether to keep going and quits if not.
pub fn run(cmd: &str, args: &[&str]) {
    if dry_run() {
        return println!("{} {cmd} {}", "[dry-run] would run:".dimmed(), args.join(" "));
    }
    check(cmd, args, Command::new(cmd).args(args).status());
}

fn check(cmd: &str, args: &[&str], result: io::Result<ExitStatus>) {
    let command = format!("{cmd} {}", args.join(" "));
    let error = match result {
        Ok(status) if status.success() => return log(&format!("ok: {command}")),
        Ok(status) => format!("`{command}` failed ({status})"),
        Err(e) => format!("Could not run `{cmd}`: {e}"),
    };

    log(&format!("FAILED: {error}"));
    ui::error(&error);
    println!("  Details are in {}", log_path().display());
    let keep_going = Confirm::with_theme(&ui::theme())
        .with_prompt("Continue anyway? (No quits LazyArch)")
        .default(false)
        .interact()
        .unwrap_or(false);

    if !keep_going {
        exit(1);
    }
}

/// Writes a root-owned file (under /etc) by piping `content` into `sudo tee`.
pub fn write_root(path: &str, content: &str) {
    if dry_run() {
        return println!("{} {path}:\n{content}", "[dry-run] would write".dimmed());
    }
    let result = Command::new("sudo").args(["tee", path]).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().and_then(
        |mut child| {
            child.stdin.take().expect("stdin is piped").write_all(content.as_bytes())?;
            child.wait()
        },
    );
    check("sudo", &["tee", path], result);
}

pub fn sudo(args: &[&str]) {
    run("sudo", args);
}

/// Runs a command silently and reports whether it succeeded. For checks only.
pub fn succeeds(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd).args(args).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

/// A command's stdout, empty if it can't run. For read-only checks.
pub fn stdout(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .map_or_else(|_| String::new(), |o| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Set by every login; without it nothing under ~ can be found.
pub fn home() -> String {
    std::env::var("HOME").expect("HOME is not set")
}

pub fn user() -> String {
    std::env::var("USER").expect("USER is not set")
}

/// True only if every package is installed.
pub fn is_installed(packages: &[&str]) -> bool {
    succeeds("pacman", &[&["-Q"], packages].concat())
}

pub fn is_enabled(unit: &str) -> bool {
    succeeds("systemctl", &["is-enabled", "--quiet", unit])
}

/// `--needed` skips what's already installed. No `--noconfirm`, so pacman
/// shows what it's about to install and asks first.
pub fn pacman_install(packages: &[&str]) {
    sudo(&[&["pacman", "-S", "--needed"], packages].concat());
}

/// Copies `path` to `path.bak` once, so the original config is never lost.
pub fn backup(path: &str) {
    let bak = format!("{path}.bak");
    if Path::new(path).exists() && !Path::new(&bak).exists() {
        ui::info(&format!("Backing up {path} to {bak}..."));
        sudo(&["cp", path, &bak]);
    }
}

pub struct Gpus {
    pub intel: bool,
    pub amd: bool,
    pub nvidia: bool,
    /// An NVIDIA card older than Turing (GTX 16xx), which nvidia-open doesn't support.
    pub nvidia_legacy: bool,
}

/// Every GPU vendor present, so hybrid laptops (Intel/AMD + NVIDIA) report both.
pub fn detect_gpus() -> Gpus {
    // pciutils (lspci) is part of the base install.
    parse_gpus(&stdout("lspci", &[]))
}

fn parse_gpus(lspci: &str) -> Gpus {
    let text = lspci.to_lowercase();
    let gpus: Vec<&str> =
        text.lines().filter(|l| l.contains("vga") || l.contains("3d controller") || l.contains("display")).collect();
    let has = |names: &[&str]| gpus.iter().any(|l| names.iter().any(|n| l.contains(n)));

    // lspci names the chip right after the vendor, e.g. "NVIDIA Corporation GP106 [GeForce GTX 1060]".
    // Fermi to Volta (GF, GK, GM, GP, GV) predate Turing. Unknown names count as new:
    // brand new cards show up as "Device 2c05" until pci.ids catches up.
    let legacy = gpus.iter().any(|l| {
        l.split("nvidia corporation ").nth(1).and_then(|rest| rest.split_whitespace().next()).is_some_and(|chip| {
            ["gf", "gk", "gm", "gp", "gv"].iter().any(|p| chip.starts_with(p))
                && chip[2..].starts_with(|c: char| c.is_ascii_digit())
        })
    });

    Gpus {
        intel: has(&["intel"]),
        amd: has(&["amd", "radeon", "advanced micro"]),
        nvidia: has(&["nvidia"]),
        nvidia_legacy: legacy,
    }
}

#[cfg(test)]
mod tests {
    use super::{os_id, parse_gpus};

    #[test]
    fn parse_gpus_flags_old_nvidia() {
        let gtx1060 = "01:00.0 VGA compatible controller: NVIDIA Corporation GP106 [GeForce GTX 1060 6GB] (rev a1)";
        let gtx1650 = "01:00.0 VGA compatible controller: NVIDIA Corporation TU117 [GeForce GTX 1650] (rev a1)";
        let rtx3060 = "01:00.0 3D controller: NVIDIA Corporation GA106M [GeForce RTX 3060 Mobile / Max-Q] (rev a1)";
        let unknown = "01:00.0 VGA compatible controller: NVIDIA Corporation Device 2c05 (rev a1)";
        let intel = "00:02.0 VGA compatible controller: Intel Corporation Alder Lake-P GT2 [Iris Xe Graphics] (rev 0c)";

        let old = parse_gpus(gtx1060);
        assert!(old.nvidia && old.nvidia_legacy && !old.intel);
        for new in [gtx1650, rtx3060, unknown] {
            let g = parse_gpus(new);
            assert!(g.nvidia && !g.nvidia_legacy, "{new}");
        }
        let hybrid = parse_gpus(&format!("{intel}\n{rtx3060}"));
        assert!(hybrid.intel && hybrid.nvidia && !hybrid.amd);
    }

    #[test]
    fn os_id_reads_only_id() {
        assert_eq!(os_id("NAME=\"Arch Linux\"\nID=arch\nBUILD_ID=rolling\n"), "arch");
        assert_eq!(os_id("NAME=EndeavourOS\nID=\"endeavouros\"\nID_LIKE=\"arch\"\n"), "endeavouros");
        assert_eq!(os_id("NAME=\"Manjaro Linux\"\nID=manjaro\nID_LIKE=arch\n"), "manjaro");
        assert_eq!(os_id("NAME=\"CachyOS Linux\"\nID=cachyos\nID_LIKE=arch\n"), "cachyos");
        assert_eq!(os_id(""), "");
    }
}
