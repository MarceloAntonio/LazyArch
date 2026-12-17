use crate::system::{backup, sudo};
use crate::ui;

const PATH: &str = "/etc/pacman.conf";

pub fn done() -> bool {
    std::fs::read_to_string(PATH).is_ok_and(|c| has_candy(&c))
}

/// Only an active line counts: `#ILoveCandy` is off.
fn has_candy(conf: &str) -> bool {
    conf.lines().any(|l| l.trim() == "ILoveCandy")
}

pub fn run() {
    if !ui::confirm_plan(&[
        ("Edit", &[PATH]),
        ("Turn on", &["colors", "parallel downloads", "progress bar", "ILoveCandy"]),
    ]) {
        return;
    }

    backup(PATH);

    ui::info("Enabling colors, parallel downloads and progress bar...");
    sudo(&[
        "sed",
        "-i",
        "-e",
        "s/^#Color/Color/",
        "-e",
        "s/^#ParallelDownloads/ParallelDownloads/",
        "-e",
        "s/^NoProgressBar/#NoProgressBar/",
        PATH,
    ]);

    if !done() {
        ui::info("Adding ILoveCandy...");
        sudo(&["sed", "-i", "/^Color$/a ILoveCandy", PATH]);
    }

    ui::success("Pacman configured!");
}

#[cfg(test)]
mod tests {
    use super::has_candy;

    #[test]
    fn commented_candy_does_not_count() {
        assert!(has_candy("[options]\nColor\nILoveCandy\n"));
        assert!(!has_candy("[options]\nColor\n#ILoveCandy\n"));
        assert!(!has_candy(""));
    }
}
