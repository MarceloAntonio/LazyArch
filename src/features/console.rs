use crate::system::{pacman_install, sudo};
use crate::ui;

// Aligned by hand, keep it a table.
#[rustfmt::skip]
const TOOLS: [(&str, &[&str]); 3] = [
    ("Bash completion (Tab completes commands and options)", &["bash-completion"]),
    ("tmux (terminal sessions that survive closing the window)", &["tmux"]),
    ("locate (fast file search)",                              &["plocate"]),
];

pub fn run() {
    let packages = ui::pick_packages("Select console tools to install", &TOOLS);
    if packages.is_empty() {
        return;
    }

    pacman_install(&packages);
    if packages.contains(&"plocate") {
        ui::info("Building the file index (refreshed daily)...");
        sudo(&["systemctl", "enable", "--now", "plocate-updatedb.timer"]);
        // The timer's first run can be hours away, so build the index now.
        sudo(&["updatedb"]);
    }
    ui::success("Console tools installed! Open a new terminal to use them.");
}
