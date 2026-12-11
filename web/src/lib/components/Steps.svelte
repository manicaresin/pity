<script>
	import { FLAG_COLORS } from '#lib/content.js';

	// seven small flags hanging from a gently sagging line
	const mini = Array.from({ length: 7 }, (_, i) => {
		const t = (i + 0.5) / 7;
		return { x: 20 + 260 * t - 13, y: 40 - 4 * t + 36 * 4 * t * (1 - t), c: FLAG_COLORS[i % 5] };
	});
</script>

<section class="band" id="how" aria-labelledby="how-title">
	<div class="wrap">
		<h2 id="how-title">How it works</h2>
		<p class="lead">
			No settings to study and no browser add-ons to forget. Pitypleasure works underneath every app, at the
			place where your device looks up the address of every website.
		</p>
		<div class="steps">
			<article class="step">
				<svg viewBox="0 0 300 150" aria-hidden="true">
					<rect x="95" y="22" width="110" height="106" rx="14" fill="var(--sky)" />
					<path
						d="M150 46 v44 M130 72 l20 20 20-20"
						stroke="#f8efdc"
						stroke-width="9"
						fill="none"
						stroke-linecap="round"
						stroke-linejoin="round"
					/>
					<rect x="122" y="102" width="56" height="8" rx="4" fill="#d39623" />
				</svg>
				<div>
					<h3>Install once</h3>
					<p>One download, one approval. It starts protecting straight away, with no account and no setup.</p>
				</div>
			</article>
			<article class="step">
				<svg viewBox="0 0 300 150" aria-hidden="true">
					<path d="M150 18 L214 40 V80 C214 112 186 130 150 140 C114 130 86 112 86 80 V40Z" fill="var(--sky)" />
					<path d="M150 18 L214 40 V80 C214 112 186 130 150 140Z" fill="#000" opacity=".15" />
					<path d="M106 110 L138 64 L152 84 L164 70 L196 110Z" fill="#f8efdc" />
					<circle cx="60" cy="58" r="14" fill="#d54a23" />
					<circle cx="240" cy="58" r="14" fill="#4f7a3a" />
					<circle cx="60" cy="104" r="14" fill="#d39623" />
					<circle cx="240" cy="104" r="14" fill="#2c5f8f" />
				</svg>
				<div>
					<h3>Your whole device, every user</h3>
					<p>
						Every browser, every app, private windows too. On computers it covers every account, including
						ones made later. SafeSearch is switched on for Google, Bing, DuckDuckGo and YouTube.
					</p>
				</div>
			</article>
			<article class="step">
				<svg viewBox="0 0 300 150" aria-hidden="true">
					<path d="M20 40 Q150 70 280 36" stroke="var(--soft)" stroke-width="2" fill="none" />
					{#each mini as f, i (i)}
						<rect x={f.x} y={f.y.toFixed(1)} width="26" height="34" fill={f.c} stroke="rgba(0,0,0,.15)" />
					{/each}
					<text
						x="150"
						y="132"
						text-anchor="middle"
						font-family="Fraunces Variable,Georgia,serif"
						font-size="24"
						font-weight="650"
						fill="var(--ink)">7 days</text
					>
				</svg>
				<div>
					<h3>A wait, not a wall</h3>
					<p>
						You can always leave. If you ask to remove it, the remove button opens after seven days. You get a
						gentle word each day, and you can choose to stay at any time.
					</p>
				</div>
			</article>
		</div>
	</div>
</section>

<style>
	.steps {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 28px;
		margin-top: 44px;
	}

	.step {
		background: var(--card);
		border: 1px solid var(--line);
		border-radius: 18px;
		padding: 24px;
	}

	svg {
		width: 100%;
		height: 150px;
		display: block;
		margin-bottom: 18px;
		border-radius: 12px;
		background: color-mix(in srgb, var(--sky) 10%, var(--card));
	}

	p {
		color: var(--soft);
		margin-top: 8px;
	}

	@media (max-width: 900px) {
		.steps {
			grid-template-columns: minmax(0, 1fr);
		}

		.step {
			display: grid;
			grid-template-columns: 150px minmax(0, 1fr);
			gap: 18px;
			align-items: center;
		}

		svg {
			margin: 0;
			height: 130px;
		}
	}

	@media (max-width: 600px) {
		.step {
			display: block;
		}

		svg {
			height: 140px;
			margin-bottom: 16px;
		}
	}
</style>
