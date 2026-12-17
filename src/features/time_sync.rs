use crate::system::{stdout, sudo};
use crate::ui;

pub fn done() -> bool {
    stdout("timedatectl", &["show", "--property=NTP", "--value"]).trim() == "yes"
}

pub fn run() {
    if !ui::confirm_plan(&[("Enable", &["automatic time sync (NTP)"])]) {
        return;
    }

    ui::info("Enabling automatic time sync (NTP)...");
    sudo(&["timedatectl", "set-ntp", "true"]);

    ui::success("Clock will stay in sync automatically.");
    println!("  Tip: dual booting and Windows shows the wrong time? Make Windows use UTC:");
    println!("  https://wiki.archlinux.org/title/System_time#UTC_in_Microsoft_Windows");
}
