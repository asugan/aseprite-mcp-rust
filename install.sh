#!/bin/sh
# Install aseprite-mcp-rust from GitHub Releases on macOS or Linux.
#
#   curl -fsSL https://github.com/asugan/aseprite-mcp-rust/releases/latest/download/install.sh | sh
#
# Options, as flags or environment variables:
#   --version TAG       ASEPRITE_MCP_VERSION       Release to install, e.g. v0.1.0 (default: latest)
#   --install-dir DIR   ASEPRITE_MCP_INSTALL_DIR   Where to put the executable (default: ~/.local/bin)
# Pass flags through a pipe with `sh -s --`:
#   curl -fsSL .../install.sh | sh -s -- --version v0.1.0
#
# ASEPRITE_MCP_DOWNLOAD_URL replaces the GitHub download folder (it must hold the archive and
# SHA256SUMS), for mirrors and testing.
#
# The script downloads one archive, verifies its SHA-256 checksum, copies the executable into the
# install folder and runs `aseprite-mcp-rust --check`. It does not edit shell profiles or use sudo.

set -eu

REPO=asugan/aseprite-mcp-rust
NAME=aseprite-mcp-rust

say() {
  printf '%s\n' "$*"
}

err() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

usage() {
  cat <<EOF
Install $NAME from GitHub Releases.

Usage: install.sh [--version TAG] [--install-dir DIR]

  --version TAG       Release to install, e.g. v0.1.0 (default: latest)
  --install-dir DIR   Where to put the executable (default: ~/.local/bin)
  -h, --help          Show this help
EOF
}

download() {
  if command -v curl > /dev/null 2>&1; then
    curl -fsSL --retry 3 -o "$2" "$1"
  elif command -v wget > /dev/null 2>&1; then
    wget -q -O "$2" "$1"
  else
    err "curl or wget is required"
  fi
}

sha256() {
  if command -v sha256sum > /dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  elif command -v shasum > /dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d ' ' -f 1
  elif command -v openssl > /dev/null 2>&1; then
    openssl dgst -sha256 -r "$1" | cut -d ' ' -f 1
  else
    err "sha256sum, shasum or openssl is required to verify the download"
  fi
}

# Sets $target to the release target for this machine.
detect_target() {
  os=$(uname -s)
  arch=$(uname -m)
  case $arch in
    x86_64 | amd64) arch=x86_64 ;;
    aarch64 | arm64) arch=aarch64 ;;
    *) err "no prebuilt binary for $arch. Build from source: cargo install --git https://github.com/$REPO --locked" ;;
  esac
  case $os in
    Linux)
      # Static binaries: they run on any distribution, glibc or musl.
      target=$arch-unknown-linux-musl
      ;;
    Darwin)
      # A shell running under Rosetta 2 reports x86_64 on Apple Silicon.
      if [ "$arch" = x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2> /dev/null || true)" = 1 ]; then
        arch=aarch64
      fi
      target=$arch-apple-darwin
      ;;
    MINGW* | MSYS* | CYGWIN* | Windows_NT)
      err "on Windows, run this in PowerShell instead:
  powershell -ExecutionPolicy Bypass -c \"irm https://github.com/$REPO/releases/latest/download/install.ps1 | iex\""
      ;;
    *) err "no prebuilt binary for $os. Build from source: cargo install --git https://github.com/$REPO --locked" ;;
  esac
}

main() {
  version=${ASEPRITE_MCP_VERSION:-latest}
  dir=${ASEPRITE_MCP_INSTALL_DIR:-${HOME:?HOME is not set}/.local/bin}
  while [ $# -gt 0 ]; do
    case $1 in
      --version)
        [ $# -ge 2 ] || err "--version needs a value, e.g. --version v0.1.0"
        version=$2
        shift 2
        ;;
      --install-dir)
        [ $# -ge 2 ] || err "--install-dir needs a folder"
        dir=$2
        shift 2
        ;;
      -h | --help)
        usage
        return 0
        ;;
      *) err "unknown option: $1 (see --help)" ;;
    esac
  done
  case $version in latest | v*) ;; *) version=v$version ;; esac

  if [ -n "${ASEPRITE_MCP_DOWNLOAD_URL:-}" ]; then
    base=${ASEPRITE_MCP_DOWNLOAD_URL%/}
  elif [ "$version" = latest ]; then
    base=https://github.com/$REPO/releases/latest/download
  else
    base=https://github.com/$REPO/releases/download/$version
  fi

  detect_target
  archive=$NAME-$target.tar.gz

  tmp=$(mktemp -d 2> /dev/null || mktemp -d -t "$NAME")
  staged=
  trap 'rm -rf "$tmp"; if [ -n "$staged" ]; then rm -f "$staged"; fi' EXIT
  trap 'exit 1' HUP INT TERM

  say "Downloading $archive ($version)"
  download "$base/$archive" "$tmp/$archive" ||
    err "could not download $base/$archive. Check the version and your connection."
  download "$base/SHA256SUMS" "$tmp/SHA256SUMS" || err "could not download $base/SHA256SUMS"

  expected=$(awk -v f="$archive" '$2 == f || $2 == "*" f { print $1 }' "$tmp/SHA256SUMS")
  [ -n "$expected" ] || err "SHA256SUMS has no entry for $archive"
  actual=$(sha256 "$tmp/$archive")
  [ "$actual" = "$expected" ] || err "checksum mismatch for $archive: expected $expected, got $actual"
  say "Checksum verified"

  tar -xzf "$tmp/$archive" -C "$tmp"
  src=$tmp/$NAME-$target/$NAME
  [ -f "$src" ] || err "$archive does not contain $NAME"

  mkdir -p "$dir" || err "cannot create $dir"
  dir=$(CDPATH='' cd -- "$dir" && pwd)
  dest=$dir/$NAME
  # Copy next to the destination, then rename: a running server keeps its old file.
  staged=$dest.tmp.$$
  cp "$src" "$staged" || err "cannot write to $dir"
  chmod 755 "$staged"
  mv -f "$staged" "$dest"
  staged=

  installed=$("$dest" --version) || err "$dest was installed but does not run"
  say "Installed $installed to $dest"

  case ":$PATH:" in
    *":$dir:"*) ;;
    *)
      say ""
      say "$dir is not on your PATH. To run $NAME by name, add this line to your shell"
      say "profile (~/.zshrc, ~/.bashrc or ~/.profile) and open a new terminal:"
      say "  export PATH=\"$dir:\$PATH\""
      ;;
  esac

  say ""
  if "$dest" --check; then
    say ""
    say "Next, add the server to your MCP client. For Claude Code:"
    say "  claude mcp add aseprite -- $dest"
  else
    say ""
    say "$NAME is installed, but the check above failed. Install Aseprite, or set"
    say "ASEPRITE_PATH to its executable in your MCP client's settings, then run:"
    say "  $dest --check"
  fi
  say ""
  say "Other clients: https://github.com/$REPO/blob/main/docs/clients.md"
}

main "$@"
