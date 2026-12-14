#!/usr/bin/env bash
# Test install.sh (macOS, Linux) or install.ps1 (Windows) against a local copy of a release.
#
# Usage: bash .github/scripts/test-install.sh [BINARY]
#
# Packages BINARY (default: target/debug/aseprite-mcp-rust) the way the release workflow does,
# serves it over HTTP on 127.0.0.1 and runs the installer for this OS: a first install, an
# update over the installed copy, and a download whose checksum does not match.
set -euo pipefail

name=aseprite-mcp-rust
case $(uname -s) in
  Linux) os=linux target=$(uname -m)-unknown-linux-musl ;;
  Darwin) os=macos target=$(uname -m | sed 's/arm64/aarch64/')-apple-darwin ;;
  MINGW* | MSYS* | CYGWIN*) os=windows target=x86_64-pc-windows-msvc ;;
  *) echo "unsupported OS: $(uname -s)" >&2; exit 1 ;;
esac
exe=
[ $os = windows ] && exe=.exe
bin=${1:-${CARGO_TARGET_DIR:-target}/debug/$name$exe}
version=$("$bin" --version)
root=$(pwd)

work=$(mktemp -d)
cleanup() {
  # The server writes its own PID: on Windows, $! is a Git Bash process, not python.exe.
  if [ -f "$work/server.pid" ]; then
    pid=$(cat "$work/server.pid")
    if [ $os = windows ]; then taskkill //F //PID "$pid" > /dev/null 2>&1 || true; else kill "$pid" 2> /dev/null || true; fi
  fi
  # Windows releases files a moment after the process exits.
  for _ in 1 2 3 4 5; do
    rm -rf "$work" 2> /dev/null && return 0
    sleep 1
  done
  echo "warning: could not remove $work" >&2
}
trap cleanup EXIT

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

# A release folder, and a copy whose SHA256SUMS does not match the archive.
dir=$name-$target
mkdir -p "$work/stage/$dir" "$work/release" "$work/tampered"
cp "$bin" README.md LICENSE "$work/stage/$dir/"
if [ $os = windows ]; then
  archive=$dir.zip
  (cd "$work/stage" && 7z a -tzip -bso0 -bsp0 "../release/$archive" "$dir")
else
  archive=$dir.tar.gz
  (cd "$work/stage" && tar -czf "../release/$archive" "$dir")
fi
(
  cd "$work/release"
  if command -v sha256sum > /dev/null; then sha256sum -- * > SHA256SUMS; else shasum -a 256 -- * > SHA256SUMS; fi
)
cp "$work/release/$archive" "$work/tampered/"
awk '{ c = substr($1, 1, 1); print (c == "0" ? "f" : "0") substr($1, 2) "  " $2 }' \
  "$work/release/SHA256SUMS" > "$work/tampered/SHA256SUMS"
cmp -s "$work/release/SHA256SUMS" "$work/tampered/SHA256SUMS" && fail "could not tamper with SHA256SUMS"

# On Windows, python3 can be a Microsoft Store placeholder.
python=python3
[ $os = windows ] && python=python
port=$("$python" -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
"$python" - "$port" "$work" "$work/server.pid" > /dev/null 2>&1 <<'EOF' &
import functools, http.server, os, sys
port, root, pid_file = int(sys.argv[1]), sys.argv[2], sys.argv[3]
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=root)
server = http.server.ThreadingHTTPServer(('127.0.0.1', port), handler)
with open(pid_file, 'w') as f:
    f.write(str(os.getpid()))
server.serve_forever()
EOF
for _ in $(seq 1 50); do
  curl -fsS -o /dev/null "http://127.0.0.1:$port/release/SHA256SUMS" 2> /dev/null && break
  sleep 0.2
done
url=http://127.0.0.1:$port/release
bad_url=http://127.0.0.1:$port/tampered
lower() { tr '[:upper:]' '[:lower:]'; }

check_installed() {
  local installed=$1/$name$exe
  [ -x "$installed" ] || fail "$installed was not installed"
  [ "$("$installed" --version)" = "$version" ] || fail "$installed --version is not '$version'"
  echo "ok: $2"
}

if [ $os = windows ]; then
  # Windows PowerShell 5.1, the version every Windows 10 and 11 machine has.
  winps() { powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass "$@"; }
  installer=$(cygpath -w "$root/install.ps1")
  first=$(cygpath -w "$work/first")

  # As users run it: piped into Invoke-Expression, options from the environment.
  ASEPRITE_MCP_DOWNLOAD_URL=$url ASEPRITE_MCP_INSTALL_DIR=$first \
    winps -Command "Get-Content -Raw -LiteralPath '$installer' | Invoke-Expression; if (-not \$?) { exit 1 }"
  check_installed "$work/first" "install through Invoke-Expression"
  user_path=$(winps -Command "[Environment]::GetEnvironmentVariable('Path', 'User')" | lower)
  case "$user_path" in
    *"$(printf '%s' "$first" | lower)"*) echo "ok: install folder added to the user PATH" ;;
    *) fail "user PATH lacks $first: $user_path" ;;
  esac

  ASEPRITE_MCP_DOWNLOAD_URL=$url winps -File "$installer" -InstallDir "$first" -NoModifyPath
  check_installed "$work/first" "update over an installed copy, with parameters"

  if ASEPRITE_MCP_DOWNLOAD_URL=$bad_url winps -File "$installer" -InstallDir "$(cygpath -w "$work/bad")" -NoModifyPath; then
    fail "installed despite a checksum mismatch"
  fi
else
  ASEPRITE_MCP_DOWNLOAD_URL=$url ASEPRITE_MCP_INSTALL_DIR=$work/first sh "$root/install.sh"
  check_installed "$work/first" "install with sh"

  ASEPRITE_MCP_DOWNLOAD_URL=$url sh -s -- --install-dir "$work/first" < "$root/install.sh"
  check_installed "$work/first" "update over an installed copy, flags through sh -s --"

  if ASEPRITE_MCP_DOWNLOAD_URL=$bad_url sh "$root/install.sh" --install-dir "$work/bad"; then
    fail "installed despite a checksum mismatch"
  fi
fi
[ ! -e "$work/bad/$name$exe" ] || fail "a binary was installed despite a checksum mismatch"
echo "ok: checksum mismatch rejected"
echo "All installer tests passed on $os"
