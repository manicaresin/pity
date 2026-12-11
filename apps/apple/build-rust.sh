#!/bin/sh
# On a Mac: build the Rust engine for iPhone/iPad devices and simulators into
# build/PityCore.xcframework, and fetch the public blocklist into ios/Resources.
# Needs: rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT="$HERE/../.."
for t in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
	IPHONEOS_DEPLOYMENT_TARGET=16.0 cargo build --manifest-path "$HERE/rust/Cargo.toml" --release --target "$t"
done
OUT="$HERE/build"
rm -rf "$OUT" && mkdir -p "$OUT/sim"
lipo -create -output "$OUT/sim/libpity_apple.a" \
	"$ROOT/target/aarch64-apple-ios-sim/release/libpity_apple.a" "$ROOT/target/x86_64-apple-ios/release/libpity_apple.a"
xcodebuild -create-xcframework \
	-library "$ROOT/target/aarch64-apple-ios/release/libpity_apple.a" -headers "$HERE/rust/include" \
	-library "$OUT/sim/libpity_apple.a" -headers "$HERE/rust/include" \
	-output "$OUT/PityCore.xcframework"
LIST="$HERE/ios/Resources/blocklist.txt"
mkdir -p "$(dirname "$LIST")"
if [ ! -s "$LIST" ]; then
	if [ -n "${PITY_LIST_FILE:-}" ]; then cp "$PITY_LIST_FILE" "$LIST"; else
		curl -fsSL --retry 3 -o "$LIST" https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts
	fi
fi
test "$(grep -c '^0\.0\.0\.0 ' "$LIST")" -gt 20000 || { echo "blocklist looks wrong" >&2; rm -f "$LIST"; exit 1; }
