#!/bin/sh
# Everything the app needs before Gradle runs: the Rust engine for phones
# (arm64, arm32) and emulators (x86_64) in app/src/main/jniLibs, and the public
# blocklist in app/src/main/assets. Gradle calls this before every build. Needs ANDROID_NDK_HOME (or ANDROID_HOME with one NDK
# installed) and: rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
NDK="${ANDROID_NDK_HOME:-$(ls -d "${ANDROID_HOME:-/opt/android-sdk}"/ndk/* 2>/dev/null | sort -V | tail -1)}"
HOST=$(uname -s | tr 'A-Z' 'a-z')-x86_64
BIN="$NDK/toolchains/llvm/prebuilt/$HOST/bin"
API=26
test -x "$BIN/clang" || { echo "Android NDK not found (set ANDROID_NDK_HOME)" >&2; exit 1; }
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$BIN/aarch64-linux-android$API-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$BIN/armv7a-linux-androideabi$API-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$BIN/x86_64-linux-android$API-clang"
# Android 15+ devices may use 16 KB memory pages.
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-z,max-page-size=16384"
for pair in aarch64-linux-android:arm64-v8a armv7-linux-androideabi:armeabi-v7a x86_64-linux-android:x86_64; do
	target=${pair%%:*}
	abi=${pair#*:}
	cargo build --manifest-path "$HERE/rust/Cargo.toml" --release --target "$target"
	mkdir -p "$HERE/app/src/main/jniLibs/$abi"
	cp "$HERE/../../target/$target/release/libpity_android.so" "$HERE/app/src/main/jniLibs/$abi/"
done

LIST="$HERE/app/src/main/assets/blocklist.txt"
if [ ! -s "$LIST" ]; then
	mkdir -p "$(dirname "$LIST")"
	if [ -n "${PITY_LIST_FILE:-}" ]; then cp "$PITY_LIST_FILE" "$LIST"; else
		curl -fsSL --retry 3 -o "$LIST" https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts
	fi
fi
test "$(grep -c '^0\.0\.0\.0 ' "$LIST")" -gt 20000 || { echo "blocklist looks wrong" >&2; rm -f "$LIST"; exit 1; }
