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
npm run build   # writes web/build/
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
is copied into `web/build/` on every build.

### Option A: from GitHub (builds on every push)

In the Catalyst console, open your project, then **Slate**, and create an app from this GitHub repository:

- Branch: `main`
- Root directory: `web`
- Framework: Svelte (SvelteKit)
- Install command: `npm ci`
- Build command: `npm run build`
- Output directory: `build`
- Node.js: 22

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
catalyst slate:link --source "$(pwd)/build" --name pitypleasure --framework static -ni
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
