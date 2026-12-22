#!/bin/sh
set -eu

REPO="haverfalat/tracksy"
INSTALL_DIR="${TRACKSY_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ASSET="tracksy-macos-arm64.tar.gz" ;;
      x86_64) ASSET="tracksy-macos-x86_64.tar.gz" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64|amd64) ASSET="tracksy-linux-x86_64.tar.gz" ;;
      *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS (on Windows, use install.ps1)" >&2
    exit 1
    ;;
esac

URL="https://github.com/$REPO/releases/latest/download/$ASSET"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading $ASSET..."
curl -fsSL "$URL" -o "$TMP/$ASSET"
tar -xzf "$TMP/$ASSET" -C "$TMP"

mkdir -p "$INSTALL_DIR"
mv "$TMP/tracksy" "$INSTALL_DIR/tracksy"
chmod +x "$INSTALL_DIR/tracksy"

echo "Installed tracksy to $INSTALL_DIR/tracksy"

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    LINE="export PATH=\"$INSTALL_DIR:\$PATH\""
    SHELL_NAME="$(basename "${SHELL:-sh}")"
    case "$SHELL_NAME" in
      zsh) RC="$HOME/.zshrc" ;;
      bash) RC="$HOME/.bashrc" ;;
      *) RC="$HOME/.profile" ;;
    esac
    if [ ! -f "$RC" ] || ! grep -Fq "$INSTALL_DIR" "$RC"; then
      printf '\n%s\n' "$LINE" >> "$RC"
      echo "Added $INSTALL_DIR to PATH in $RC"
      echo "Restart your terminal or run: source $RC"
    fi
    ;;
esac
