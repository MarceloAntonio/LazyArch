use crate::features::aur;
use crate::system::{self, detect_gpus, is_installed, pacman_install};
use crate::ui::{self, OrQuit};
use dialoguer::Select;

const EDITIONS: [(&str, &str); 2] =
    [("Free", "davinci-resolve"), ("Studio (needs a paid license)", "davinci-resolve-studio")];

pub fn done() -> bool {
    EDITIONS.iter().any(|(_, package)| is_installed(&[package]))
}

/// The one feature that uses the AUR: the `davinci-resolve` package is maintained
/// there and handles Blackmagic's download, so we never run remote scripts.
pub fn run() {
    let Some(helper) = aur::installed_helper() else {
        ui::warn("DaVinci Resolve comes from the AUR. Install an AUR helper first (Base System > Install AUR Helper).");
        return;
    };

    let names: Vec<&str> = EDITIONS.iter().map(|(name, _)| *name).collect();
    let idx = Select::with_theme(&ui::theme())
        .report(false)
        .with_prompt("Select a DaVinci Resolve edition")
        .items(&names)
        .default(0)
        .interact()
        .or_quit();

    // Resolve needs GPU compute (OpenCL/CUDA) to run at all.
    let gpus = detect_gpus();
    let mut compute = vec![];
    if gpus.nvidia {
        compute.push("opencl-nvidia");
    }
    if gpus.amd {
        compute.push("rocm-opencl-runtime");
    }
    if gpus.intel {
        compute.push("intel-compute-runtime");
    }
    let package = EDITIONS[idx].1;
    let build = format!("{package} from the AUR with {helper} (~3 GB download, ~12 GB free while building)");
    if !ui::confirm_plan(&[("Install", &compute), ("Build", &[&build])]) {
        return;
    }

    if !compute.is_empty() {
        ui::info("Installing GPU compute support...");
        pacman_install(&compute);
    }

    ui::info(&format!("Building {package} with {helper} (this takes a while)..."));
    system::run(helper, &["-S", package]);

    ui::success("DaVinci Resolve installed! Open it from your app menu.");
}
