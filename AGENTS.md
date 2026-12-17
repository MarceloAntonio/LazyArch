# AGENTS.md

LazyArch is an interactive post-install tool for Arch Linux, in Rust. A beginner runs `lazy-arch` on a fresh install and picks drivers, audio, apps and dev tools from a menu. Write for that user: clear messages, safe defaults, nothing risky or destructive without asking.

## Commands

```bash
cargo fmt                              # CI runs cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- --help                    # safe: prints flags, touches nothing
.github/check-packages.sh              # every package name exists (needs pacman)
podman build -t lazyarch-test -f tests/docker/Dockerfile . && podman run --rm lazyarch-test   # real features in an Arch container
```

CI runs all of these, plus `shellcheck` on the shell scripts, on every PR to `main`.

Never run a feature on your own machine to test it: features install packages and edit `/etc`. Locally, only `--help`, the `done()` checks (read-only) and `cargo test`. Anything else goes in the Arch container (`tests/docker/run.sh`, also run by CI) or an Arch VM. The container has no systemd, so features that enable services still need a VM.

## How the code fits together

- `src/menu.rs` holds `FEATURES`, the single table that generates the menu, the CLI flags, `--help` and First Setup.
- `src/system.rs` has the helpers every feature uses: `run`, `sudo`, `pacman_install`, `is_installed`, `is_enabled`, `backup`, `write_root`, `detect_gpus`, plus `stdout` (read a command's output for a check), `home` and `user`.
- `src/features/<name>.rs`, one per feature, each with `pub fn run()` and `pub fn done() -> bool`. `done()` is a read-only check of the system: it greys out finished items and feeds the done/total count per category. Features without state (lists, maintenance) use `done: None` in the table and stay out of the count.
- `docs/` is the website (GitHub Pages, static, no build step). Its feature list lives in `docs/assets/features.js`: update it when a feature's packages or commands change.
- Every prompt uses `ui::theme()`, and every `Select`/`MultiSelect` sets `.report(false)` so the menu never piles up on screen.

To add a feature: create the file (copy `ssd.rs` for a simple one, `languages.rs` for a package list, `mirrors.rs` for one that writes config), add `pub mod` to `src/features/mod.rs` in alphabetical order, add one line to `FEATURES`, then update the Features list and the `--help` block in `README.md` and add a line under `[Unreleased]` in `CHANGELOG.md`.

## Rules

These are decisions already made. Don't reverse them unless the maintainer asks.

**Software sources**
- Official repos only. The single exception: DaVinci Resolve comes from the AUR, through the installed helper (`aur::installed_helper()`).
- No third-party container images, no remote scripts (`curl | bash`), no downloaded binaries.
- Every package name you add must pass `.github/check-packages.sh`. Arch renames packages (`nvidia` → `nvidia-open`, `iptables-nft` → `iptables`), and one wrong name aborts the whole pacman transaction. A new lowercase string that isn't a package (a command, a unit) goes in `.github/not-packages.txt`.

**Running commands**
- Use `system::run`, `system::sudo` or `system::pacman_install` for actions. They check the exit code and ask whether to continue. `system::succeeds` is only for silent checks.
- Never `--noconfirm`: pacman shows what it will install and asks.
- `pacman -Syu`, never `pacman -Sy` (a partial upgrade is unsupported).
- LazyArch refuses to run as root. Use `sudo` per command, only where root is needed.

**Editing the system**
- `system::backup(path)` before the first edit of a config file.
- Write root-owned files with `system::write_root`, never through a temp file.
- No fixed paths in `/tmp`: another user can create them first. Build or download under `~/.cache/lazyarch` or a `mktemp -d` dir.
- Edits are idempotent: running a feature twice changes nothing the second time (see `shell.rs` `append_missing`).
- Never delete user data (configs, keys, home directories). There is no uninstall or revert feature, by design.

**Code**
- Keep it small: option lists are `const` tables `[(name, &[packages])]`, marked `#[rustfmt::skip]` to stay aligned. Reuse the helpers in `system.rs` and `ui.rs` before writing new ones.
- No new crates unless std, `dialoguer`, `colored` and `libc` really can't do it.
- Logic that can break quietly (parsing, escaping, generated files, package selection) gets one small `#[cfg(test)]` test. See `menu.rs`, `shell.rs`, `gaming.rs`.
- Comments explain why, not what.

**Language**
- Everything is in English: code, comments, messages to the user, docs, commit messages, workflows. No i18n.

## Commits and releases

- Small, focused commits with an imperative subject ("Add printer setup", "Fix multilib order").
- No `Co-Authored-By` or any other mention of AI in commits or PRs. The maintainer is the author.
- `main` is the only long-lived branch. PRs target `main` and need a green CI.
- Removing or renaming a CLI flag breaks users' scripts: that needs a major version.
- Release: bump `version` in `Cargo.toml`, rename `[Unreleased]` in `CHANGELOG.md` to `[x.y.z] - YYYY-MM-DD`, update "What's new" in `README.md`, commit, then `git tag vX.Y.Z && git push && git push origin vX.Y.Z`. The Release workflow publishes the binary and its `.sha256`, which `Install.sh` verifies.

## Regressions

### 2026-12-17 - Pacman Configuration never adds ILoveCandy when "#ILoveCandy" is present
- **Cause:** `src/features/pacman_config.rs` checked `content.contains("ILoveCandy")`, which also matches the commented line, while `done()` wanted the exact line.
- **Test:** `commented_candy_does_not_count` in `src/features/pacman_config.rs`, run with `cargo test`
- **Rule:** a config check matches whole, uncommented lines (`lines().any(|l| l.trim() == …)`), never `contains`, and `run()` reuses `done()` instead of a second check.
