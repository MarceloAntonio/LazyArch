#!/bin/bash
# Runs inside the container (see Dockerfile). Exits non-zero on the first failure.
# No systemd in a container, so features that enable services are not covered here.
set -euo pipefail

bin=./target/release/lazy-arch

# Answers every prompt with "y" + Enter, through a pty so dialoguer accepts it.
feed() {
  (for _ in $(seq 40); do sleep 1; printf 'y\r'; done) | script -qec "$bin $*" /dev/null >/dev/null || true
}

step() { echo; echo "== $*"; }

step "cargo test"
cargo test --quiet

step "package names exist"
.github/check-packages.sh

step "shellcheck"
shellcheck Install.sh Uninstall.sh .github/check-packages.sh tests/docker/run.sh

step "--help"
$bin --help >/dev/null

step "--pacman, twice: the second run changes nothing"
feed --pacman
grep -qx ILoveCandy /etc/pacman.conf
cp /etc/pacman.conf /tmp/pacman.conf.first
feed --pacman
diff /tmp/pacman.conf.first /etc/pacman.conf

step "--base-fonts installs the Noto fonts"
feed --base-fonts
pacman -Q noto-fonts noto-fonts-cjk noto-fonts-emoji

step "--microcode without mkinitcpio skips and installs nothing"
feed --microcode
for p in intel-ucode amd-ucode; do
  if pacman -Q "$p" >/dev/null 2>&1; then echo "$p was installed"; exit 1; fi
done

echo; echo "All container checks passed."
