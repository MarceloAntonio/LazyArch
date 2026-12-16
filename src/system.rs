use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio, exit};

use dialoguer::Confirm;

use crate::ui;

/// The `ID=` of /etc/os-release, e.g. "arch" or "endeavouros". Empty if unknown.
pub fn distro() -> String {
    os_id(&fs::read_to_string("/etc/os-release").unwrap_or_default())
}

fn os_id(os_release: &str) -> String {
    os_release.lines().find_map(|l| l.strip_prefix("ID=")).unwrap_or("").trim_matches('"').to_lowercase()
}

/// Runs a command. On failure, asks whether to keep going and quits if not.
pub fn run(cmd: &str, args: &[&str]) {
    check(cmd, args, Command::new(cmd).args(args).status());
}

fn check(cmd: &str, args: &[&str], result: io::Result<ExitStatus>) {
    let error = match result {
        Ok(status) if status.success() => return,
        Ok(status) => format!("`{cmd} {}` failed ({status})", args.join(" ")),
        Err(e) => format!("Could not run `{cmd}`: {e}"),
    };

    ui::error(&error);
    let keep_going =
        Confirm::new().with_prompt("Continue anyway? (No quits LazyArch)").default(false).interact().unwrap_or(false);

    if !keep_going {
        exit(1);
    }
}

/// Writes a root-owned file (under /etc) by piping `content` into `sudo tee`.
pub fn write_root(path: &str, content: &str) {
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
}

/// Every GPU vendor present, so hybrid laptops (Intel/AMD + NVIDIA) report both.
pub fn detect_gpus() -> Gpus {
    pacman_install(&["pciutils"]);

    let output = Command::new("lspci").output().expect("Failed to run lspci");
    let text = String::from_utf8_lossy(&output.stdout).to_lowercase();
    let gpus: Vec<&str> =
        text.lines().filter(|l| l.contains("vga") || l.contains("3d controller") || l.contains("display")).collect();
    let has = |names: &[&str]| gpus.iter().any(|l| names.iter().any(|n| l.contains(n)));

    Gpus { intel: has(&["intel"]), amd: has(&["amd", "radeon", "advanced micro"]), nvidia: has(&["nvidia"]) }
}

#[cfg(test)]
mod tests {
    use super::os_id;

    #[test]
    fn os_id_reads_only_id() {
        assert_eq!(os_id("NAME=\"Arch Linux\"\nID=arch\nBUILD_ID=rolling\n"), "arch");
        assert_eq!(os_id("NAME=EndeavourOS\nID=\"endeavouros\"\nID_LIKE=\"arch\"\n"), "endeavouros");
        assert_eq!(os_id("NAME=\"Manjaro Linux\"\nID=manjaro\nID_LIKE=arch\n"), "manjaro");
        assert_eq!(os_id("NAME=\"CachyOS Linux\"\nID=cachyos\nID_LIKE=arch\n"), "cachyos");
        assert_eq!(os_id(""), "");
    }
}
