#!/usr/bin/env bash
# Build, check and package one release target.
#
# Usage: bash .github/scripts/package.sh TARGET [OUT_DIR]
#
# Writes aseprite-mcp-rust-TARGET.tar.gz (or .zip on Windows) to OUT_DIR (default: dist).
# Archive names carry no version, so the latest release always has the same download URLs.
# Runs on bash 3.2, the default on macOS.
set -euo pipefail

target=$1
out=${2:-dist}
name=aseprite-mcp-rust
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)

exe=
case $target in *-windows-*) exe=.exe ;; esac

cargo build --profile dist --locked --target "$target"
bin=${CARGO_TARGET_DIR:-target}/$target/dist/$name$exe

fail() {
  echo "::error::$target: $1"
  exit 1
}

# Run the binary when this machine can execute it. Intel macOS builds run under Rosetta 2.
run=
case $target in
  x86_64-apple-darwin)
    if [ "$(uname -m)" = arm64 ]; then
      if arch -x86_64 /usr/bin/true 2>/dev/null; then run="arch -x86_64"; else run=skip; fi
    fi
    ;;
esac
if [ "$run" = skip ]; then
  echo "::notice::Rosetta 2 is not available; skipping the $target smoke test"
else
  got=$($run "$bin" --version)
  [ "$got" = "$name $version" ] || fail "--version printed '$got', expected '$name $version'"
  $run "$bin" --help > /dev/null
fi

# Release binaries must run without extra system libraries.
case $target in
  *-linux-musl)
    file "$bin" | grep -Eq 'statically linked|static-pie linked' || fail "binary is not static: $(file -b "$bin")"
    ;;
  *-windows-msvc)
    if grep -aqiE 'vcruntime140|api-ms-win-crt-' "$bin"; then
      fail "binary needs the Visual C++ runtime; check .cargo/config.toml"
    fi
    ;;
esac

dir=$name-$target
stage=$(mktemp -d)
mkdir "$stage/$dir"
cp "$bin" README.md LICENSE CHANGELOG.md "$stage/$dir/"
case $target in
  *-windows-*)
    archive=$dir.zip
    (cd "$stage" && 7z a -tzip -bso0 -bsp0 "$archive" "$dir")
    ;;
  *)
    archive=$dir.tar.gz
    (cd "$stage" && COPYFILE_DISABLE=1 tar -czf "$archive" "$dir")
    ;;
esac
mkdir -p "$out"
mv "$stage/$archive" "$out/"
rm -rf "$stage"
echo "Packaged $out/$archive ($(wc -c < "$out/$archive" | tr -d ' ') bytes)"
