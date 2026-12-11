#!/bin/sh
# Build the Linux package: packaging/linux/build-deb.sh  ->  out/pitypleasure_<version>_<arch>.deb
# Needs: cargo, dpkg-deb, curl. Run from anywhere.
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
cd "$ROOT"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
ARCH=$(dpkg --print-architecture)
MAINTAINER="${MAINTAINER:-Pitypleasure <support@pitypleasure.com>}"
LIST_URL="https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts"

cargo build --release -p pity
PKG="$ROOT/target/deb/pitypleasure_${VERSION}_${ARCH}"
rm -rf "$PKG"
install -d "$PKG/DEBIAN" "$PKG/usr/bin" "$PKG/usr/lib/pitypleasure" "$PKG/usr/lib/systemd/system" \
	"$PKG/usr/share/pitypleasure" "$PKG/usr/share/doc/pitypleasure"
install -m 0755 target/release/pity "$PKG/usr/bin/pity"
install -m 0755 packaging/linux/firewall "$PKG/usr/lib/pitypleasure/firewall"
install -m 0644 packaging/linux/pitypleasure.nft "$PKG/usr/lib/pitypleasure/pitypleasure.nft"
install -m 0644 packaging/linux/pitypleasure.service "$PKG/usr/lib/systemd/system/pitypleasure.service"
for d in opt/chrome chromium opt/edge brave; do
	install -D -m 0644 packaging/linux/policies/pitypleasure.json "$PKG/etc/$d/policies/managed/pitypleasure.json"
done
for s in postinst prerm postrm; do install -m 0755 "packaging/linux/debian/$s" "$PKG/DEBIAN/$s"; done
install -m 0644 packaging/linux/debian/conffiles "$PKG/DEBIAN/conffiles"

# The public list ships inside the package, so blocking works offline from the first second.
LIST="$PKG/usr/share/pitypleasure/blocklist.txt"
if [ -n "${PITY_LIST_FILE:-}" ]; then cp "$PITY_LIST_FILE" "$LIST"; else curl -fsSL --retry 3 -o "$LIST" "$LIST_URL"; fi
test "$(grep -c '^0\.0\.0\.0 ' "$LIST")" -gt 20000 || { echo "blocklist looks wrong" >&2; exit 1; }
cp packaging/COPYRIGHT "$PKG/usr/share/doc/pitypleasure/copyright"

SIZE=$(du -sk --exclude=DEBIAN "$PKG" | cut -f1)
cat > "$PKG/DEBIAN/control" <<CONTROL
Package: pitypleasure
Version: $VERSION
Architecture: $ARCH
Maintainer: $MAINTAINER
Installed-Size: $SIZE
Depends: nftables, curl, passwd
Section: net
Priority: optional
Homepage: https://pitypleasure.com
Description: free porn blocker for every user and every app
 Pitypleasure filters name lookups for the whole computer, so adult sites are
 blocked in every browser and app, for every user account, now and later.
 Search engines are kept on SafeSearch. Removal waits seven days, with a
 caring word each day; choosing to stay clears the wait.
CONTROL
mkdir -p out
dpkg-deb --root-owner-group --build "$PKG" "out/pitypleasure_${VERSION}_${ARCH}.deb"
