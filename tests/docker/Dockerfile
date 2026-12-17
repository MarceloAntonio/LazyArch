# Throwaway Arch to run LazyArch for real, away from the developer's machine.
# Build and run from the repo root:
#   podman build -t lazyarch-test -f tests/docker/Dockerfile . && podman run --rm lazyarch-test
# --noconfirm here only sets up the test box; LazyArch itself never uses it.
# The official Arch image, from GitHub's registry like CI.
FROM ghcr.io/archlinux/archlinux:latest

# Same as CI: check-packages.sh needs multilib for lib32-* and steam.
RUN printf "\n[multilib]\nInclude = /etc/pacman.d/mirrorlist\n" >> /etc/pacman.conf \
    && pacman -Syu --noconfirm --needed rust base-devel sudo git shellcheck \
    && useradd -m tester \
    && echo 'tester ALL=(ALL) NOPASSWD: ALL' > /etc/sudoers.d/tester

COPY --chown=tester:tester . /home/tester/LazyArch
USER tester
WORKDIR /home/tester/LazyArch
RUN cargo build --release

CMD ["tests/docker/run.sh"]
