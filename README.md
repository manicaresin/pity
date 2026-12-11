# Pitypleasure

Pitypleasure.com: relief from porn addiction. Freedom is always there; we give a way to it.

A voluntary porn blocker for Windows, macOS, Linux, Android, iPhone and iPad. One install blocks
pornography system-wide, in every browser and app, for every user. When temptation asks to remove it,
removal waits seven days, with a caring word each day.

| Folder | What it is |
|---|---|
| `web/` | The website: SvelteKit 3, pure CSS, every page prerendered to static HTML |
| `core/` | The shared Rust engine: blocklist, DNS answers, 7-day lock, custom sites |
| `apps/` | The apps: desktop service (Linux, Windows, macOS), Android, iPhone/iPad |
| `packaging/` | Installers: `.deb`, Windows `.exe`, macOS `.pkg` |
| `ARCHITECTURE.md` | How each operating system is covered, and its honest limits |

## Apps

Every push builds all installers in GitHub Actions (`.github/workflows/apps.yml`), installs each
one on a real machine of its kind, and checks that adult sites are blocked and that uninstalling
waits. Pushing a tag such as `v0.1.0` attaches every installer to a draft GitHub release.

| Platform | Installer | Install |
|---|---|---|
| Linux (Debian, Ubuntu, Mint, Pop!_OS) | `pitypleasure_<version>_amd64.deb` / `_arm64.deb` | `sudo apt install ./pitypleasure_*.deb` |
| Windows 10/11 (64-bit) | `Pitypleasure-<version>-windows-x64-setup.exe` | Double-click |
| macOS 11+ (Apple silicon and Intel) | `Pitypleasure-<version>-macos.pkg` | Double-click |
| Android 8+ | `Pitypleasure-<version>-android.apk` | Open on the phone, allow "install unknown apps" |
| iPhone / iPad 16+ | Xcode project in `apps/apple/ios` | Needs an Apple developer account (see below) |

After installing, on any computer:

```bash
pity status
```
```bash
pity add site-one.com site-two.com
```
```bash
pity remove
```

`pity remove` starts the 7-day wait; `pity stay` clears it. Uninstalling works after the wait:
`sudo apt remove pitypleasure` on Linux, Settings › Apps on Windows,
`sudo "/Library/Application Support/Pitypleasure/uninstall"` on macOS.

### Android: strongest protection (optional, for your own phone)

Device owner mode makes the app impossible to remove or switch off until the 7 days pass,
then lifts itself. It can only be set on a phone with no accounts added yet (fresh or after a reset),
from a computer with `adb`:

```bash
adb shell dpm set-device-owner com.pitypleasure.app/.AdminReceiver
```

### Before publishing

What only the owner can do, because it needs your own accounts and keys:

- **Android**: CI signs with a throwaway debug key, which works for testing. For updates and the Play Store, create
  your own upload key and set `PITY_KEYSTORE`, `PITY_KEYSTORE_PASSWORD`, `PITY_KEY_ALIAS`, `PITY_KEY_PASSWORD`
  (as GitHub secrets). Keep that key safe: every future update must be signed with it.
- **Windows**: the installer is not code-signed, so SmartScreen warns ("More info › Run anyway"). A code-signing
  certificate removes the warning.
- **macOS**: the `.pkg` is not signed or notarized, so macOS blocks a double-click (right-click › Open works).
  A Developer ID Installer certificate (`MAC_INSTALLER_IDENTITY`) plus notarization removes this.
- **iPhone/iPad**: Apple must approve the Family Controls entitlement for distribution, and the content filter
  needs the Network Extension capability. Set your team in `apps/apple/ios/project.yml`, then build in Xcode.
- **Linux**: set `MAINTAINER="Your Name <you@example.com>"` when running `build-deb.sh`.

## Website

```bash
cd web
npm ci
npm test        # parser and SEO-length checks
npm run check   # Svelte type check
npm run build   # writes web/dist/
```

What the build contains:

- `index.html`: the full page as plain HTML, readable without JavaScript
- SEO: title, description, canonical, Open Graph and Twitter tags, JSON-LD (`Organization`, `WebSite`, `WebPage`, `SoftwareApplication`, `FAQPage`)
- `/llms.txt`: plain-text summary for AI assistants, generated from the same content as the page
- `/sitemap.xml`, `/robots.txt`, `/og.jpg` (1200×630), icons, `404.html`
- Fonts are bundled. The site makes no requests to other domains.

All copy lives in `web/src/lib/content.js`. Change it there and the page, the FAQ schema and `llms.txt` all update together.

## Deploy to Zoho Catalyst (Slate)

The build is static files, so Slate only has to serve them. `web/static/.catalyst/slate-config.toml`
is copied into the output on every build.

### Option A: from GitHub (builds on every push)

Slate's default settings work as they are:

| Slate field | Value |
|---|---|
| Build Path | `dist` |
| Install Command | `npm install` |
| Build Command | `npm run build` |
| Node.js (if offered) | 22 |

This works from the repository root (the root `package.json` builds `web/` and copies the result
to `./dist`) and also if you set Slate's root directory to `web` (it then builds straight into `web/dist`).

### Option B: from your computer with the Catalyst CLI

```bash
npm install -g zcatalyst-cli
```
```bash
catalyst login
```
```bash
cd web && npm ci && npm run build
```
```bash
catalyst slate:link --source "$(pwd)/dist" --name pitypleasure --framework static -ni
```
```bash
catalyst deploy slate pitypleasure -m "Website" -ni
```

Check the Development URL first, then deploy to Production:

```bash
catalyst deploy slate pitypleasure --production -ni
```

Finally map `pitypleasure.com` to the Slate app under its domain settings.

## Engine

```bash
cargo test
```
```bash
cargo run -p pity-core --example check -- www.google.com cdn.adult-example.com dns.google
```
