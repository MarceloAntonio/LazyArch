use crate::system::{is_installed, pacman_install};
use crate::ui;

const FONTS: [&str; 3] = ["noto-fonts", "noto-fonts-cjk", "noto-fonts-emoji"];

pub fn done() -> bool {
    is_installed(&FONTS)
}

pub fn run() {
    if !ui::confirm_plan(&[("Install", &FONTS)]) {
        return;
    }

    pacman_install(&FONTS);
    ui::success("Fonts installed! Text in any language and emoji now display instead of empty boxes.");
}
