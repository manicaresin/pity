#!/bin/sh
# Build the Windows installer from Linux: packaging/windows/build.sh -> out/Pitypleasure-<version>-windows-x64-setup.exe
# Needs: rustup target x86_64-pc-windows-gnu, mingw-w64, nsis, curl.
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
LIST_URL="https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts"
cargo build --release -p pity --target x86_64-pc-windows-gnu
W=packaging/windows
cp target/x86_64-pc-windows-gnu/release/pity.exe "$W/pity.exe"
if [ -n "${PITY_LIST_FILE:-}" ]; then cp "$PITY_LIST_FILE" "$W/blocklist.txt"; else curl -fsSL --retry 3 -o "$W/blocklist.txt" "$LIST_URL"; fi
test "$(grep -c '^0\.0\.0\.0 ' "$W/blocklist.txt")" -gt 20000 || { echo "blocklist looks wrong" >&2; exit 1; }
sed 's/$/\r/' packaging/COPYRIGHT > "$W/COPYRIGHT.txt"
mkdir -p out
makensis -V2 -DVERSION="$VERSION" "$W/pitypleasure.nsi"
rm -f "$W/pity.exe" "$W/blocklist.txt" "$W/COPYRIGHT.txt"
