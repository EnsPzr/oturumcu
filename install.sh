#!/bin/sh
# oturumcu installer for macOS and Linux.
#   curl -fsSL https://raw.githubusercontent.com/EnsPzr/oturumcu/main/install.sh | sh
# Options (environment variables):
#   OTURUMCU_INSTALL_DIR  where to put the binary (default: ~/.local/bin)
#   OTURUMCU_VERSION      release tag to install, e.g. v0.1.0 (default: latest)
set -eu

REPO="EnsPzr/oturumcu"
INSTALL_DIR="${OTURUMCU_INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${OTURUMCU_VERSION:-latest}"

say() { printf '  %s\n' "$*"; }
fail() { printf '  error: %s\n' "$*" >&2; exit 1; }

os=$(uname -s)
arch=$(uname -m)
case "$os" in
  Darwin) os_part="apple-darwin" ;;
  Linux) os_part="unknown-linux-musl" ;;
  *) fail "unsupported system: $os (on Windows use install.ps1)" ;;
esac
case "$arch" in
  x86_64 | amd64) arch_part="x86_64" ;;
  arm64 | aarch64) arch_part="aarch64" ;;
  *) fail "unsupported CPU: $arch" ;;
esac
# Rosetta: an Intel shell on Apple Silicon still gets the native build.
if [ "$os" = "Darwin" ] && [ "$arch_part" = "x86_64" ] \
  && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = "1" ]; then
  arch_part="aarch64"
fi

asset="oturumcu-${arch_part}-${os_part}.tar.gz"
if [ "$VERSION" = "latest" ]; then
  base="https://github.com/$REPO/releases/latest/download"
else
  base="https://github.com/$REPO/releases/download/$VERSION"
fi

if command -v curl >/dev/null 2>&1; then
  dl() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
  dl() { wget -qO "$2" "$1"; }
else
  fail "curl or wget is required"
fi
command -v tar >/dev/null 2>&1 || fail "tar is required"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT INT TERM

say "Downloading ${asset}..."
dl "$base/$asset" "$tmp/$asset" || fail "download failed: $base/$asset"

if dl "$base/$asset.sha256" "$tmp/$asset.sha256" 2>/dev/null; then
  expected=$(cut -d ' ' -f 1 <"$tmp/$asset.sha256")
  if command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum "$tmp/$asset" | cut -d ' ' -f 1)
  else
    actual=$(shasum -a 256 "$tmp/$asset" | cut -d ' ' -f 1)
  fi
  [ "$expected" = "$actual" ] || fail "checksum mismatch"
  say "Checksum OK."
fi

tar -xzf "$tmp/$asset" -C "$tmp"
mkdir -p "$INSTALL_DIR"
cp "$tmp/oturumcu" "$INSTALL_DIR/oturumcu"
chmod 755 "$INSTALL_DIR/oturumcu"
say "Installed: $INSTALL_DIR/oturumcu"

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    say "$INSTALL_DIR is not on your PATH. Add this line to your shell profile:"
    say "  export PATH=\"$INSTALL_DIR:\$PATH\""
    ;;
esac
say "Run: oturumcu"
