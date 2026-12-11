<script>
	import { onMount } from 'svelte';
	import { parseSites, toDomain } from '#lib/domains.js';

	const DAY = 864e5;
	const KEY = 'pp-mylist-v1';

	/** @typedef {{ d: string, until: number | null }} Entry */

	/** @type {Entry[]} */
	let list = $state([
		{ d: 'reddit.com', until: null },
		{ d: 'x.com', until: null }
	]);
	let input = $state('');
	let now = $state(Date.now());
	let added = $state('');
	let rejected = $state('');

	const visible = $derived(list.filter((e) => !e.until || e.until > now));

	onMount(() => {
		try {
			const saved = JSON.parse(localStorage.getItem(KEY) || 'null');
			if (Array.isArray(saved)) {
				list = saved.filter((e) => e && typeof e.d === 'string' && toDomain(e.d) === e.d);
			}
		} catch {
			// private mode or blocked storage: the demo still works for this visit
		}
	});

	function save() {
		now = Date.now();
		list = list.filter((e) => !e.until || e.until > now);
		try {
			localStorage.setItem(KEY, JSON.stringify(list));
		} catch {
			// nothing to do; the list simply isn't remembered
		}
	}

	/** @param {SubmitEvent} ev */
	function block(ev) {
		ev.preventDefault();
		const { sites, rejected: bad } = parseSites(input);
		if (!sites.length && !bad.length) {
			added = 'Type a site first, for example example.com';
			rejected = '';
			return;
		}
		let fresh = 0;
		let already = 0;
		for (const d of sites) {
			const hit = list.find((e) => e.d === d);
			if (hit && hit.until) {
				hit.until = null;
				fresh++;
			} else if (hit) {
				already++;
			} else {
				list.unshift({ d, until: null });
				fresh++;
			}
		}
		save();
		added =
			(fresh ? `Blocked ${fresh} ${fresh === 1 ? 'site' : 'sites'} for every user. ` : '') +
			(already ? `${already} already on your list.` : '');
		rejected = bad.length
			? `Not a web address: ${bad.slice(0, 4).join(', ')}${bad.length > 4 ? ` and ${bad.length - 4} more` : ''}`
			: '';
		if (!bad.length) input = '';
	}

	/** @param {Entry} e */
	function toggle(e) {
		if (e.until) {
			e.until = null;
			added = `${e.d} stays blocked. Good choice.`;
		} else {
			e.until = Date.now() + 7 * DAY;
			added = `${e.d} stays blocked for 7 more days. You can keep it blocked at any time.`;
		}
		rejected = '';
		save();
	}

	/** @param {number} until */
	const daysLeft = (until) => Math.ceil((until - now) / DAY);
</script>

<section class="band" id="mylist" aria-labelledby="mylist-title">
	<div class="wrap grid">
		<div>
			<h2 id="mylist-title">Add any site. Blocked for everyone, everywhere.</h2>
			<p class="lead">
				Found something the lists missed, or a site that's a trigger for you? Type it in. Add one site, or
				paste many at once.
			</p>
			<ul class="facts">
				<li>
					<svg viewBox="0 0 40 40" aria-hidden="true"
						><circle cx="20" cy="20" r="20" fill="#1e4c72" /><path
							d="M11 14h18M11 20h18M11 26h12"
							stroke="#f8efdc"
							stroke-width="3"
							stroke-linecap="round"
						/></svg
					>
					<div>
						<b>Every browser, every app</b><span
							>Blocking happens where your device looks up web addresses, so Chrome, Safari, Firefox, Edge,
							private windows and apps are all covered the same way.</span
						>
					</div>
				</li>
				<li>
					<svg viewBox="0 0 40 40" aria-hidden="true"
						><circle cx="20" cy="20" r="20" fill="#d39623" /><circle cx="14" cy="16" r="4.5" fill="#1b2733" /><circle
							cx="26"
							cy="16"
							r="4.5"
							fill="#1b2733"
						/><path d="M6 30c1-5 4-7 8-7s7 2 8 7M18 30c1-5 4-7 8-7s7 2 8 7" fill="#1b2733" /></svg
					>
					<div>
						<b>Every user on the device</b><span
							>Your list is saved once for the whole device. Every account is covered, including ones made
							later.</span
						>
					</div>
				</li>
				<li>
					<svg viewBox="0 0 40 40" aria-hidden="true"
						><circle cx="20" cy="20" r="20" fill="#d54a23" /><path d="M14 11h12v18l-6-4-6 4z" fill="#f8efdc" /></svg
					>
					<div>
						<b>Instant to add, slow to remove</b><span
							>Sites are blocked the moment you add them. Unblocking one follows the same 7-day promise, so a
							hard night can't open a back door.</span
						>
					</div>
				</li>
			</ul>
		</div>

		<div class="device inset" role="group" aria-labelledby="mltitle">
			<div class="bar"><i></i><i></i><i></i><span id="mltitle">Pitypleasure: my blocked sites (all users)</span></div>
			<div class="dbody">
				<form class="addrow" onsubmit={block} novalidate>
					<label for="sitesin">Add one site or many</label>
					<textarea
						id="sitesin"
						bind:value={input}
						placeholder={'example.com\nhttps://www.another-site.net/page\nthird-site.org, fourth-site.io'}
						spellcheck="false"
						autocapitalize="off"
					></textarea>
					<button class="btn solid" type="submit">Block</button>
				</form>
				<p class="hint">
					Separate with new lines, commas or spaces. Full links work too. Subdomains are blocked as well.
				</p>
				<p class="result" aria-live="polite">{added}{#if rejected}<span class="bad">{rejected}</span>{/if}</p>
				<div class="lhead">
					<b>{visible.length} {visible.length === 1 ? 'site' : 'sites'} blocked</b>
					<span>Example entries. Your list starts empty.</span>
				</div>
				<ul class="sites">
					{#each visible as e (e.d)}
						<li class="site" class:wait={e.until}>
							<span class="d">{e.d}</span>
							<span class="st"
								>{#if e.until}Still blocked. Unblocks in {daysLeft(e.until)}
									{daysLeft(e.until) === 1 ? 'day' : 'days'}{:else}Blocked for every user{/if}</span
							>
							<button type="button" onclick={() => toggle(e)}>{e.until ? 'Keep blocked' : 'Unblock'}</button>
						</li>
					{:else}
						<li class="empty">No sites yet. Add one above.</li>
					{/each}
				</ul>
			</div>
		</div>
	</div>
</section>

<style>
	.grid {
		display: grid;
		grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr);
		gap: 48px;
		align-items: start;
	}

	.facts {
		margin: 26px 0 0;
		padding: 0;
		list-style: none;
		display: grid;
		gap: 16px;
	}

	.facts li {
		display: grid;
		grid-template-columns: 40px minmax(0, 1fr);
		gap: 14px;
		align-items: start;
	}

	.facts svg {
		width: 40px;
		height: 40px;
	}

	.facts b {
		display: block;
	}

	.facts span {
		color: var(--soft);
	}

	.addrow {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 12px;
		align-items: end;
	}

	.addrow label {
		grid-column: 1 / -1;
		font-weight: 600;
	}

	textarea {
		width: 100%;
		min-height: 96px;
		resize: vertical;
		font: 16px/1.5 var(--text);
		color: var(--ink);
		background: var(--bg);
		border: 1.5px solid var(--line);
		border-radius: 12px;
		padding: 12px 14px;
	}

	.hint {
		font-size: 14px;
		color: var(--soft);
		margin-top: 8px;
	}

	.result {
		min-height: 1.5em;
		font-size: 15px;
		margin-top: 10px;
	}

	.bad {
		color: var(--red);
	}

	.lhead {
		display: flex;
		justify-content: space-between;
		align-items: baseline;
		gap: 12px;
		flex-wrap: wrap;
		margin-top: 18px;
		padding-top: 16px;
		border-top: 1px solid var(--line);
	}

	.lhead b {
		font-size: 17px;
	}

	.lhead span {
		font-size: 14px;
		color: var(--soft);
	}

	.sites {
		list-style: none;
		margin: 10px 0 0;
		padding: 0;
		display: grid;
		gap: 8px;
		max-height: 330px;
		overflow: auto;
	}

	.site {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: 4px 12px;
		align-items: center;
		padding: 10px 12px;
		border-radius: 12px;
		background: var(--bg);
		border: 1px solid var(--line);
	}

	.d {
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	.st {
		grid-column: 1;
		font-size: 13px;
		color: var(--soft);
	}

	.site.wait .st {
		color: var(--red);
	}

	.site button {
		grid-row: 1 / 3;
		grid-column: 2;
		min-height: 44px;
		padding: 0 14px;
		border-radius: 999px;
		border: 1.5px solid var(--line);
		background: transparent;
		color: var(--ink);
		font: 600 14px var(--text);
		cursor: pointer;
	}

	.site button:hover {
		background: color-mix(in srgb, var(--ink) 6%, transparent);
	}

	.empty {
		color: var(--soft);
		font-size: 15px;
		padding: 14px 0;
	}

	@media (max-width: 900px) {
		.grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (max-width: 600px) {
		.addrow {
			grid-template-columns: minmax(0, 1fr);
		}

		.addrow .btn {
			width: 100%;
		}
	}
</style>
