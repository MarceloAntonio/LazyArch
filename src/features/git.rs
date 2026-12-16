use crate::system::{self, pacman_install, succeeds};
use crate::ui::{self, OrQuit};
use dialoguer::{Confirm, Input};

pub fn done() -> bool {
    succeeds("git", &["config", "--global", "user.name"])
}

pub fn run() {
    ui::info("Git Configuration\n");

    let name: String = Input::with_theme(&ui::theme()).with_prompt("Git user name").interact_text().or_quit();
    let email: String = Input::with_theme(&ui::theme()).with_prompt("Git user email").interact_text().or_quit();

    if !ui::confirm_plan(&[
        ("Install", &["git", "openssh"]),
        ("Set", &["your global git name and email (~/.gitconfig)"]),
    ]) {
        return;
    }

    // ssh-keygen comes from openssh, which is not in the base install.
    pacman_install(&["git", "openssh"]);
    system::run("git", &["config", "--global", "user.name", &name]);
    system::run("git", &["config", "--global", "user.email", &email]);

    ui::success("Git configured!");

    let gen_ssh =
        Confirm::with_theme(&ui::theme()).with_prompt("Generate SSH key? (ed25519)").default(true).interact().or_quit();

    if gen_ssh {
        let home = std::env::var("HOME").expect("HOME not set");
        let key_path = format!("{}/.ssh/id_ed25519", home);

        // No -N: ssh-keygen asks for a passphrase (Enter for none) and before overwriting a key.
        system::run("ssh-keygen", &["-t", "ed25519", "-C", &email, "-f", &key_path]);

        ui::success("SSH key generated!");
        println!("\n  Add to GitHub/GitLab:");
        println!("  cat {}.pub\n", key_path);
    }
}
