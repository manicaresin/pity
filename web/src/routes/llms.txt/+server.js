// /llms.txt: a plain-text summary for AI assistants (llmstxt.org format).
// Built from the same content as the page, so it can never say something the site doesn't.
import { SITE, FAQ, PLATFORMS, PROMISES, LIMITS, AVAILABLE } from '#lib/content.js';

export const prerender = true;

export function GET() {
	const status = AVAILABLE.length
		? `Downloads available now: ${AVAILABLE.map((p) => `${p.name} (${p.download})`).join(', ')}. ${AVAILABLE.length < PLATFORMS.length ? 'The other platforms are in development. ' : ''}Pitypleasure is free on every platform.`
		: 'The apps are in development and not downloadable yet. Each download will be linked on the website as soon as it is ready. Pitypleasure will be free on every platform.';
	const body = `# ${SITE.name}

> ${SITE.name} is a free, voluntary porn blocker${AVAILABLE.length ? '' : ' (in development, not yet downloadable)'} for Windows, macOS, Linux, Android, iPhone and iPad. One install blocks pornography system-wide, in every browser and app, for every user account on the device. If the person asks to remove it, removal unlocks only after a 7-day wait, with a caring, non-judgmental message each day.

Website: ${SITE.url}/

## What it does

- Blocks adult sites at the DNS lookup, underneath every browser and app, including private windows.
- Covers every user account on computers, including accounts created later.
- Forces SafeSearch on Google, Bing, DuckDuckGo and YouTube.
- Blocks encrypted DNS (DoH) services that browsers use to bypass filters, and disables Firefox's built-in DoH via Mozilla's canary domain.
- Lets people add their own sites (one or many) to a block list that applies to every user. Adding is instant; unblocking a site waits 7 days.
- Removal waits 7 days. Changing the system clock does not skip the wait. Choosing to stay resets it.
- Family mode for children's devices: removal needs a parent's approval.
- Private: web addresses are checked on the device and forgotten. No browsing history, no account, nothing sent anywhere.
- Never hidden: the app always shows its icon and a protection notice. It is not a monitoring tool.

## Platforms (and honest limits)

${PLATFORMS.map((p) => `- ${p.name} (${p.os}): ${p.guards}. Covers: ${p.covers}. Limit: ${p.limit}.`).join('\n')}

## What it promises

${PROMISES.map(([b, t]) => `- ${b} ${t}`).join('\n')}

## What no app can honestly promise

${LIMITS.map(([b, t]) => `- ${b} ${t}`).join('\n')}

## Questions and answers

${FAQ.map((f) => `### ${f.q}\n\n${f.a}`).join('\n\n')}

## Status

${status}

Last updated: ${SITE.updated}
`;
	return new Response(body, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
}
