use crate::system::{is_enabled, is_installed, pacman_install, sudo};
use crate::ui::{self, OrQuit};
use dialoguer::Confirm;

pub fn done() -> bool {
    is_installed(&["docker"]) && is_enabled("docker")
}

pub fn run() {
    if !ui::confirm_plan(&[
        ("Install", &["docker", "docker-compose", "docker-buildx"]),
        ("Enable", &["docker.service"]),
    ]) {
        return;
    }

    pacman_install(&["docker", "docker-compose", "docker-buildx"]);
    sudo(&["systemctl", "enable", "--now", "docker"]);

    // Anyone in the docker group can start a container that mounts / and get root.
    ui::warn("Being in the 'docker' group lets you run Docker without sudo, but it is root-equivalent:");
    println!("  any program you run could use Docker to take over the whole system.");
    let group = Confirm::with_theme(&ui::theme())
        .with_prompt("Add yourself to the docker group anyway?")
        .default(false)
        .interact()
        .or_quit();

    if group {
        let user = std::env::var("USER").expect("USER not set");
        sudo(&["usermod", "-aG", "docker", &user]);
        ui::success("Docker installed! Log out and back in to use it without sudo.");
    } else {
        ui::success("Docker installed! Run it with sudo, e.g. 'sudo docker ps'.");
    }
}
