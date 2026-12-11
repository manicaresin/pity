#!/bin/sh
# Runs on an Android emulator (see .github/workflows/apps.yml): installs the APK,
# turns protection on, and checks real lookups made by the system resolver.
set -eu
APK="$1"
PKG=com.pitypleasure.app
# The address the system resolver gives a name, read from ping's first line.
# ping shows a 0.0.0.0 answer as 127.0.0.1 (it targets "this host"), so both mean blocked.
lookup() { adb shell ping -c 1 -W 2 "$1" 2>&1 | grep -o '^PING [^ ]* ([0-9.]*)' | grep -o '[0-9.]*)' | tr -d ')' || true; }
is_blocked() { [ "$1" = 0.0.0.0 ] || [ "$1" = 127.0.0.1 ]; }

# Test the test: before protection, the same name must resolve to a real address.
# (The emulator's network can take a while after boot, so wait for a real answer.)
before=""
for _ in $(seq 1 20); do
	before=$(lookup pornhub.com)
	[ -n "$before" ] && break
	sleep 3
done
echo "before protection: pornhub.com -> ${before:-no answer}"
if [ -z "$before" ] || is_blocked "$before"; then
	echo "the emulator could not resolve names on its own, so the test would prove nothing" >&2
	exit 1
fi

adb install -r "$APK"
adb shell appops set "$PKG" ACTIVATE_VPN allow   # the "allow VPN" tap, done by the test
adb shell am start -n "$PKG/.MainActivity" --ez start true
sleep 10
expect() {
	name=$1 want=$2 got=""
	for _ in 1 2 3 4 5 6; do
		got=$(lookup "$name")
		case "$want" in
			blocked) is_blocked "$got" && break ;;
			allowed) [ -n "$got" ] && ! is_blocked "$got" && break ;;
			*) [ "$got" = "$want" ] && break ;;
		esac
		sleep 3
	done
	echo "$name -> ${got:-no answer} (want $want)"
	case "$want" in
		blocked) is_blocked "$got" ;;
		allowed) [ -n "$got" ] && ! is_blocked "$got" ;;
		*) [ "$got" = "$want" ] ;;
	esac
}
expect pornhub.com blocked
expect www.xvideos.com blocked
expect example.com allowed
expect www.google.com 216.239.38.120
echo "Android filter works on a real device image."
