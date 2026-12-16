#!/bin/bash
set -euo pipefail

echo "==> Installing LazyArch..."

INSTALL_DIR="/usr/local/bin"
BINARY_NAME="lazy-arch"
REPO="MarceloAntonio/LazyArch"

# Find the download URLs of the latest GitHub release.
ASSETS=$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | grep "browser_download_url")
BINARY_URL=$(echo "$ASSETS" | grep "/$BINARY_NAME\"" | cut -d '"' -f 4 || true)
SUM_URL=$(echo "$ASSETS" | grep "/$BINARY_NAME.sha256\"" | cut -d '"' -f 4 || true)

if [ -z "$BINARY_URL" ] || [ -z "$SUM_URL" ]; then
  echo "Error: Could not find the release binary and its checksum. Check your GitHub Releases."
  exit 1
fi

# A private temp dir, not a fixed /tmp path another user could pre-create.
TMP_DIR=$(mktemp -d)
trap 'rm -rf "$TMP_DIR"' EXIT

echo "==> Downloading $BINARY_URL..."
curl -fL "$BINARY_URL" -o "$TMP_DIR/$BINARY_NAME"
curl -fsSL "$SUM_URL" -o "$TMP_DIR/$BINARY_NAME.sha256"

echo "==> Verifying checksum..."
(cd "$TMP_DIR" && sha256sum -c "$BINARY_NAME.sha256")

echo "==> Installing to $INSTALL_DIR..."
sudo install -m 755 "$TMP_DIR/$BINARY_NAME" "$INSTALL_DIR/$BINARY_NAME"

echo ""
echo "======================================="
echo " LazyArch installed successfully!"
echo "======================================="
echo "Run: lazy-arch"
echo ""
