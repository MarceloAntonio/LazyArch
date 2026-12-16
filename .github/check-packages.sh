#!/bin/bash
# Fails if a package name in src/ doesn't exist in the official repos.
# It checks every lowercase string literal, so words that aren't packages
# (commands, units, AUR names) are listed in not-packages.txt.
set -euo pipefail
cd "$(dirname "$0")/.."

IGNORE=$(grep -v '^#' .github/not-packages.txt)
missing=()

for name in $(grep -rhoE '"[a-z0-9][a-z0-9+._-]*"' src | tr -d '"' | sort -u); do
  if grep -qxF "$name" <<<"$IGNORE"; then
    continue
  fi
  if ! pacman -Si "$name" >/dev/null 2>&1 && ! pacman -Sg "$name" >/dev/null 2>&1; then
    missing+=("$name")
  fi
done

if [ ${#missing[@]} -gt 0 ]; then
  echo "Not found in the official repos: ${missing[*]}"
  echo "Fix the package name, or add the word to .github/not-packages.txt if it isn't a package."
  exit 1
fi
echo "All package names exist."
