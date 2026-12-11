# Pitypleasure: how it is built

One Rust engine (`core/`) decides everything. Each platform has a thin shell that
plugs the engine into the operating system and moves bytes.

```
            ┌──────────────── pity-core (Rust, no dependencies) ────────────────┐
 name/packet│ blocklist::decide → Block / SafeSearch / "no such name" / Allow   │
 heartbeat  │ lock::tick → 7-day wait that clock changes cannot skip             │
 commands   │ State::command: add, unblock, keep, remove, stay, status, list     │
 words      │ solace::for_day → the caring message for each day of the wait      │
            └──────▲───────────────────▲───────────────────▲─────────────────────┘
                   │ direct            │ JNI               │ C interface
      apps/desktop: `pity` service   apps/android:        apps/apple:
      Linux, Windows, macOS          VpnService (Java)    iPhone/iPad (Swift)
```

| Folder | What it is |
|---|---|
| `core/` | The engine. Pure Rust, no dependencies, 27 unit tests |
| `apps/desktop/` | `pity`: the background service and the command people type. Linux, Windows, macOS. Live tests start the real service and send it real DNS packets |
| `apps/android/` | Android app: Java shell + `rust/` (JNI library) |
| `apps/apple/` | iPhone/iPad app: Swift shell (XcodeGen project) + `rust/` (static library with `include/pity.h`) |
| `packaging/` | Installers: Linux `.deb`, Windows NSIS `.exe`, macOS `.pkg` |
| `.github/workflows/apps.yml` | Builds every installer, installs each on a real machine of its kind, checks blocking and the 7-day wait |

## What each platform does

| Platform | How blocking runs | Covers | How removal waits | Honest limit |
|---|---|---|---|---|
| **Linux** (`.deb`, systemd) | `pity serve` runs as its own user `pitypleasure`. nftables sends every port-53 lookup on the machine to it (port 5395) and refuses DNS-over-TLS (853). Only the service may reach outside DNS | Every user and app, now and later | The package's `prerm` asks `pity may-remove`; apt stops with the words of the day | Root can delete the firewall table. If the service stops, lookups fail (fail-closed), they do not bypass |
| **Windows 10/11** (`.exe`) | `pity.exe` runs as a service on 127.0.0.1:53. One NRPT rule for `.` sends every lookup there, on every adapter, including ones added later. The firewall lets port 53 reach only this computer or Cloudflare for Families, and blocks 853. Chrome, Edge, Brave and Firefox policies turn their own DoH off and keep SafeSearch on | Every user and app | The uninstaller asks `pity.exe may-remove` first and quits with the words of the day. The service refuses to stop until the wait is over; Windows restarts it if killed | An administrator can remove the service by hand or reinstall Windows |
| **macOS 11+** (`.pkg`) | The same `pity` service, as launch daemon user `_pitypleasure`. pf (the Mac's own firewall) sends every lookup to it, IPv4 and IPv6, from an anchor macOS already includes, so `/etc/pf.conf` is not edited. iCloud Private Relay is turned off for the Mac by its documented signal | Every user and app | `sudo …/Pitypleasure/uninstall` asks `pity may-remove` | An administrator can unload the daemons |
| **Android 8+** (`.apk`) | A VPN that carries only lookups: apps send them to a private address inside it, the engine answers blocked names, the rest go to Cloudflare for Families. Other traffic never enters the VPN | The phone's user | Device admin: Android shows the words of the day before removal. **Device owner** (set once with adb): uninstall is blocked, the VPN is always on and cannot be changed, Private DNS and Safe Mode are locked, until the 7 days pass; then everything lifts by itself | Without device owner, settings can still turn the VPN or admin off |
| **iPhone / iPad 16+** | A content filter (Network Extension) checks the destination of every new connection from every app. Screen Time (Family Controls) turns on Apple's adult-website limit in Safari, adds your own sites, and blocks deleting apps while the wait runs | The device | Screen Time "no deleting apps" until the 7 days pass | The person can withdraw Screen Time permission in Settings. Strongest when a trusted friend holds the Screen Time passcode |

No operating system lets an app make itself impossible for its owner to remove,
and an app that could would be dangerous in the wrong hands. Pitypleasure makes
removal slow and kind instead: that is enough for the moment that matters.

## Every lookup, step by step

1. An app asks for a name. The operating system sends the question to the local filter (firewall redirect, NRPT, VPN or content filter).
2. `blocklist::decide` walks the name from the full name up to its parent domains: at most one hash lookup per label, so 76,843 names cost the same as 10.
3. Blocked names get `0.0.0.0` / `::` at once. Search engines get their SafeSearch address (Google, Bing, DuckDuckGo, YouTube). `use-application-dns.net` (Firefox) and `mask.icloud.com` (iCloud Private Relay) get "no such name", which tells those products to keep using the filter. Known DoH resolvers are blocked.
4. Everything else goes to Cloudflare for Families (1.1.1.3, 1.0.0.3), a second, independent adult filter. If no resolver answers, the app gets "server failure" at once instead of waiting.

## The 7-day promise (`lock.rs`)

- Asking to remove (or trying to uninstall) starts the wait. Asking again does not restart it.
- Time is credited by the service's heartbeat, at most 10 hours per beat, and a clock set backwards credits nothing. Moving the clock a week ahead buys a few hours; normal sleep and restarts still count.
- "Stay" clears the wait. A missing or damaged state file loads as "guarding": damage never unlocks.
- iPhone/iPad: the heartbeat is the app opening and iOS's background refresh, so the wait can run a little longer than 7 days.

## Your own block list (`custom.rs`)

- One input takes one site or many: links, bare domains, `*.wildcards`, separated by spaces, commas or new lines. `www.` is dropped so the whole site and its subdomains are blocked.
- Saved once, in a system-wide file owned by the service (`/var/lib/pitypleasure`, `C:\ProgramData\Pitypleasure`, `/Library/Application Support/Pitypleasure/state`), so it covers every user account, including accounts made later. Only the service and administrators can write there.
- Adding is instant. Unblocking a site starts its own 7-day wait; adding it again cancels the wait.

## Privacy and safety

- No browsing history is stored or sent anywhere. Names are checked on the device and forgotten.
- Lookups that are not blocked go to Cloudflare for Families, as they would go to any DNS server. An admin can choose another filtering resolver in one file (`/etc/pitypleasure/upstream`, or `upstream` in the Windows/macOS data folder).
- Visible, never hidden: Windows lists it in Settings › Apps and the Start menu; Android shows the system VPN key; iPhone shows the filter in Settings; Linux and macOS have `pity status`.
- Floods are bounded: at most 512 lookups in flight on desktops, a bounded queue on Android. Extra ones are dropped, never piled up.

## Blocklist

[StevenBlack hosts, "porn-only"](https://github.com/StevenBlack/hosts) (MIT), 76,843 names at the time of writing. A copy ships inside every installer, so blocking works offline from the first second; each device refreshes it once a day, and a download that looks wrong (fewer than 20,000 names) is thrown away.

## Build and test

```bash
cargo test
```
```bash
cargo run -p pity-core --example check -- www.google.com cdn.adult-example.com dns.google
```

Installers (each script fetches the blocklist; set `PITY_LIST_FILE` to use a local copy):

| Installer | Command | Runs on |
|---|---|---|
| Linux `.deb` | `packaging/linux/build-deb.sh` | Linux with `dpkg-deb` |
| Windows `.exe` | `packaging/windows/build.sh` | Linux with `mingw-w64` and `nsis` |
| macOS `.pkg` | `packaging/macos/build.sh` | macOS with Xcode command line tools |
| Android `.apk` | `cd apps/android && ./gradlew assembleRelease` | Android SDK + NDK, Java 17+ |
| iPhone/iPad | `apps/apple/build-rust.sh`, then `xcodegen generate` in `apps/apple/ios` | macOS with Xcode |
