# Pitypleasure

Pitypleasure.com: relief from porn addiction. Freedom is always there; we give a way to it.

A voluntary porn blocker for Windows, macOS, Linux, Android, iPhone and iPad. One install blocks
pornography system-wide, in every browser and app, for every user. When temptation asks to remove it,
removal waits seven days, with a caring word each day.

| Folder | What it is |
|---|---|
| `web/` | The website: SvelteKit 3, pure CSS, every page prerendered to static HTML |
| `core/` | The shared Rust engine: blocklist, DNS answers, 7-day lock, custom sites |
| `ARCHITECTURE.md` | How each operating system is covered, and its honest limits |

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
cd core
cargo test
cargo run --example check -- www.google.com cdn.adult-example.com dns.google
```
