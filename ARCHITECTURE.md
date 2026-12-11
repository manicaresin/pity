# Pitypleasure: how it is built

One Rust engine (`core/`), thin native shells per platform. The engine decides;
the shell only plugs it into the operating system's network filter.

```
           ┌──────────────── pity-core (Rust, no dependencies) ───────────────┐
 DNS packet│ dns::handle → blocklist::decide → Block / SafeSearch / Allow     │
 heartbeat │ lock::tick  → 7-day cooling-off, clock-change resistant          │
 "remove"  │ lock::request_removal + solace::for_day → caring message         │
           └───────▲─────────────▲──────────────▲──────────────▲──────────────┘
          C FFI    │       JNI   │      C FFI   │     direct   │
   Swift shell (macOS,  Kotlin shell   Swift shell     Rust service
   system extension)    (Android)      (iOS/iPadOS)    (Windows, Linux)
```

## What each platform really allows

| Platform | How blocking runs | Covers | How removal is slowed | Honest limit |
|---|---|---|---|---|
| Windows 10/11 | Rust service as LocalSystem, local resolver on 127.0.0.1, firewall rules stop other DNS (53/853) and known DoH hosts | Every user, including accounts made later | Uninstaller must ask the service; the service refuses until the 7 days pass; service auto-restarts | An admin can boot Safe Mode or reinstall Windows |
| macOS 13+ | System extension (DNS proxy) in Swift, calling Rust | Every user | Our uninstaller asks the engine; the extension re-checks on launch | An admin can delete the app; strongest with a family MDM profile that marks it non-removable |
| Linux | systemd root service, local resolver, nftables redirect of port 53, block 853 | Every user | Package `prerm` script asks the service and stops if the wait isn't over | Root can do anything |
| Android 8+ | `VpnService` local DNS filter (Kotlin calls Rust), Always-on VPN + "Block connections without VPN" | The profile it's installed in; whole device in Device Owner (family) mode | Device Admin: uninstall first needs admin turned off, which opens the 7-day flow | Without Device Owner, settings can still turn it off |
| iOS / iPadOS 16+ | Screen Time API (Family Controls + ManagedSettings web content filter + our content filter) | The device | `denyAppRemoval` in ManagedSettings; in family mode Apple asks the parent | In self mode the person can turn off Screen Time permission. The strong setup: a trusted friend holds the Screen Time passcode |

No operating system lets an app make itself impossible for its owner to remove,
and an app that could would be dangerous in the wrong hands. Pitypleasure makes
removal slow and kind instead: that is enough for the moment that matters.

## Your own block list (`custom.rs`)

- One input takes one site or many: links, bare domains, `*.wildcards`, separated by
  spaces, commas or new lines. `www.` is dropped so the whole site and its subdomains are blocked.
- Saved once in a system-wide file owned by the protected service
  (`C:\ProgramData\Pitypleasure`, `/Library/Application Support/Pitypleasure`, `/var/lib/pitypleasure`),
  so it covers every user account, including accounts made later.
- It is applied at the DNS lookup, so every browser and every app is covered the same way.
- Adding is instant. Unblocking a site starts the same clock-proof 7-day wait as removing
  the app; re-adding cancels the wait. A damaged file keeps everything blocked.
- The landing page's demo uses the same parsing rules, written in JavaScript.

## Safety rules (built in, not optional)

- Never hidden: a visible app icon and a "Pitypleasure is protecting this device" notice on every platform.
- No browsing history is stored or sent anywhere. Names are checked on the device and forgotten.
- Self mode needs the device owner's own approval at install. Family mode is for children's devices only.
- If the state file is missing or damaged, protection stays on (`Lock::load` fails safe).

## Blocklists

The engine reads hosts, plain-domain and adblock formats. Candidate public sources
to evaluate (check each license before shipping): StevenBlack hosts "porn" extension,
OISD NSFW, HaGeZi NSFW. Lists update in the background; no list catches every site,
which is why SafeSearch enforcement and DoH blocking run alongside.

## Build and test

```bash
cd core && cargo test
```
```bash
cargo run --example check -- www.google.com cdn.adult-example.com dns.google
```

Cross targets: `x86_64-pc-windows-msvc`, `aarch64-apple-darwin`, `x86_64-unknown-linux-gnu`,
`aarch64-linux-android` (via cargo-ndk), `aarch64-apple-ios` (static lib for the Swift shell).
