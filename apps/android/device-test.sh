#!/bin/sh
# Runs on an Android emulator (see .github/workflows/apps.yml): installs the APK,
# turns protection on, and checks real lookups made by the system resolver.
set -eu
APK="$1"
PKG=com.pitypleasure.app
adb install -r "$APK"
adb shell appops set "$PKG" ACTIVATE_VPN allow   # the "allow VPN" tap, done by the test
adb shell am start -n "$PKG/.MainActivity" --ez start true
sleep 10
adb shell dumpsys connectivity | grep -i "VPN" | head -5 || true

# The address the system resolver gives a name, read from ping's first line.
lookup() { adb shell ping -c 1 -W 2 "$1" 2>&1 | grep -o '^PING [^ ]* ([0-9.]*)' | grep -o '[0-9.]*)' | tr -d ')' || true; }
expect() {
	name=$1 want=$2 got=""
	for _ in 1 2 3 4 5 6; do
		got=$(lookup "$name")
		case "$want" in
			blocked) [ "$got" = 0.0.0.0 ] && break ;;
			allowed) [ -n "$got" ] && [ "$got" != 0.0.0.0 ] && break ;;
			*) [ "$got" = "$want" ] && break ;;
		esac
		sleep 3
	done
	echo "$name -> ${got:-no answer} (want $want)"
	case "$want" in
		blocked) [ "$got" = 0.0.0.0 ] ;;
		allowed) [ -n "$got" ] && [ "$got" != 0.0.0.0 ] ;;
		*) [ "$got" = "$want" ] ;;
	esac
}
expect pornhub.com blocked
expect www.xvideos.com blocked
expect example.com allowed
expect www.google.com 216.239.38.120
echo "Android filter works on a real device image."
