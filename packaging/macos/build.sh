#!/bin/sh
# Build the macOS installer on a Mac: packaging/macos/build.sh -> out/Pitypleasure-<version>-macos.pkg
# Needs: rustup targets aarch64-apple-darwin and x86_64-apple-darwin, Xcode command line tools.
# Signing (optional): set MAC_INSTALLER_IDENTITY to a "Developer ID Installer: ..." identity.
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
LIST_URL="https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts"
M=packaging/macos
for t in aarch64-apple-darwin x86_64-apple-darwin; do cargo build --release -p pity --target "$t"; done

WORK=target/macos-pkg
rm -rf "$WORK"
ROOTFS="$WORK/root"
SUPPORT="$ROOTFS/Library/Application Support/Pitypleasure"
mkdir -p "$ROOTFS/usr/local/bin" "$SUPPORT" "$ROOTFS/Library/LaunchDaemons" "$WORK/resources"
lipo -create -output "$ROOTFS/usr/local/bin/pity" \
	target/aarch64-apple-darwin/release/pity target/x86_64-apple-darwin/release/pity
install -m 0755 "$M/firewall" "$M/uninstall" "$SUPPORT/"
install -m 0644 "$M/pf.rules" "$SUPPORT/"
install -m 0644 "$M/com.pitypleasure.daemon.plist" "$M/com.pitypleasure.firewall.plist" "$ROOTFS/Library/LaunchDaemons/"
if [ -n "${PITY_LIST_FILE:-}" ]; then cp "$PITY_LIST_FILE" "$SUPPORT/blocklist.txt"; else curl -fsSL --retry 3 -o "$SUPPORT/blocklist.txt" "$LIST_URL"; fi
test "$(grep -c '^0\.0\.0\.0 ' "$SUPPORT/blocklist.txt")" -gt 20000 || { echo "blocklist looks wrong" >&2; exit 1; }
cp packaging/COPYRIGHT "$SUPPORT/COPYRIGHT.txt"
cp "$M/welcome.txt" "$WORK/resources/welcome.txt"
cp packaging/COPYRIGHT "$WORK/resources/license.txt"

pkgbuild --root "$ROOTFS" --scripts "$M/scripts" --identifier com.pitypleasure.mac \
	--version "$VERSION" --install-location / --ownership recommended "$WORK/component.pkg"
cat > "$WORK/distribution.xml" <<XML
<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
    <title>Pitypleasure</title>
    <welcome file="welcome.txt" mime-type="text/plain"/>
    <license file="license.txt" mime-type="text/plain"/>
    <options customize="never" require-scripts="true" hostArchitectures="arm64,x86_64"/>
    <domains enable_localSystem="true"/>
    <volume-check><allowed-os-versions><os-version min="11.0"/></allowed-os-versions></volume-check>
    <choices-outline><line choice="default"/></choices-outline>
    <choice id="default" title="Pitypleasure"><pkg-ref id="com.pitypleasure.mac"/></choice>
    <pkg-ref id="com.pitypleasure.mac" version="$VERSION" onConclusion="none">component.pkg</pkg-ref>
</installer-gui-script>
XML
mkdir -p out
OUT="out/Pitypleasure-$VERSION-macos.pkg"
if [ -n "${MAC_INSTALLER_IDENTITY:-}" ]; then
	productbuild --distribution "$WORK/distribution.xml" --resources "$WORK/resources" --package-path "$WORK" --sign "$MAC_INSTALLER_IDENTITY" "$OUT"
else
	productbuild --distribution "$WORK/distribution.xml" --resources "$WORK/resources" --package-path "$WORK" "$OUT"
fi
echo "$OUT"
