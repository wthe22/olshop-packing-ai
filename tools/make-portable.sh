#!/usr/bin/env bash
# Build the portable program: Packing.exe and pdfium.dll in var/, no installer, and the same program as
# packing-<version>.exe. An alpha is built with the faster profile of Cargo.toml. The owner
# copies the two files to e.g. D:\Packing\ and starts Packing.exe from a shortcut; at the first start
# the program writes packing-app.toml beside itself, and the data folder (by default packing-data\) with
# parser.toml and config.toml is there too. A rebuild replaces only the two program files, so those stay.
#
# Steps:
#   1. build the release binary without bundling (npm run tauri build -- --no-bundle)
#   2. copy the binary (renamed Packing.exe, and packing-<version>.exe) and pdfium.dll into var/,
#      replacing those and nothing else
#   3. delete the stale dev builds of var/ (delete-old-builds.sh)
#
# Run from anywhere:  bash tools/make-portable.sh
# From Explorer or cmd, without a Git Bash window:  tools\make-portable.bat
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/.." && pwd)"
app="$root/app"
vendor="$root/vendor"
target="$root/target"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n1)"
case "$version" in
  *-alpha.*) profile=alpha ;;
  *) profile=release ;;
esac
release="$target/$profile"
out="$root/var"

# pdfium.dll is git-ignored; fetch it once with get-pdfium.sh (docs/development/setup.md).
if [ ! -f "$vendor/pdfium.dll" ]; then
  echo "error: $vendor/pdfium.dll is missing." >&2
  echo "Run 'bash tools/get-pdfium.sh' first: it downloads the pinned PDFium (chromium/7881)." >&2
  exit 1
fi

echo "==> Building v$version (npm run tauri build -- --no-bundle -- --profile $profile)"
( cd "$app" && npm run tauri build -- --no-bundle -- --profile "$profile" )

# Tauri names the built binary after the productName in tauri.conf.json ("Packing"); if that
# rename did not happen it is the Cargo package name (packing-app). Accept either.
product="$(sed -n 's/.*"productName"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$app/src-tauri/tauri.conf.json" | head -n1)"
exe=""
for name in "$product" "packing-app"; do
  if [ -n "$name" ] && [ -f "$release/$name.exe" ]; then
    exe="$release/$name.exe"
    break
  fi
done
if [ -z "$exe" ]; then
  echo "error: no release .exe found in $release (looked for ${product:-?}.exe and packing-app.exe)" >&2
  exit 1
fi

echo "==> Assembling the program at $out"
mkdir -p "$out"
cp "$exe" "$out/Packing.exe"
cp "$exe" "$out/packing-$version.exe"
# A Packing running from there holds it open; the same file need not be copied again.
cmp -s "$vendor/pdfium.dll" "$out/pdfium.dll" || cp "$vendor/pdfium.dll" "$out/pdfium.dll"
bash "$here/delete-old-builds.sh" "$out" "$version"

echo "==> Done"
ls -la "$out/Packing.exe" "$out/packing-$version.exe" "$out/pdfium.dll"
echo "Program: $out"
