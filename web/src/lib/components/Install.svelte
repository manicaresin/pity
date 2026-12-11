<script>
	import { PLATFORMS, AVAILABLE } from '#lib/content.js';

	const allReady = AVAILABLE.length === PLATFORMS.length;
</script>

<section class="band final" id="get" aria-labelledby="get-title">
	<div class="wrap">
		{#if AVAILABLE.length === 0}
			<h2 id="get-title">Coming soon to every device.</h2>
			<p class="lead">
				Pitypleasure will be free on Windows, macOS, Linux, Android, iPhone and iPad. The apps are in development
				and not downloadable yet. Each download will appear right here as soon as it's ready.
			</p>
		{:else}
			<h2 id="get-title">Take the first step tonight.</h2>
			<p class="lead">
				Free on every device. Pick yours and press Install. You'll be protected within a minute, and you'll never
				be judged.{allReady ? '' : ' The rest are on their way.'}
			</p>
		{/if}
		<ul class="osrow">
			{#each PLATFORMS as p (p.name)}
				<li>
					{#if p.download}
						<a class="os" href={p.download} aria-label="Install for {p.os}">Install<small>{p.os}</small></a>
					{:else}
						<div class="os soon">{p.name}<small>Coming soon</small></div>
					{/if}
				</li>
			{/each}
		</ul>
	</div>
	<svg class="ridge" viewBox="0 0 1600 170" preserveAspectRatio="none" aria-hidden="true">
		<path
			d="M0 170 L0 110 L160 60 L300 100 L470 30 L620 90 L760 50 L900 110 L1080 20 L1240 90 L1400 60 L1600 100 L1600 170Z"
			fill="var(--bg)"
			opacity=".18"
		/>
		<path d="M0 170 L0 140 Q400 80 800 130 Q1200 170 1600 120 L1600 170Z" fill="var(--pine)" />
	</svg>
</section>

<style>
	.final {
		background: linear-gradient(180deg, var(--sky2), var(--sky));
		color: var(--cream);
		padding-bottom: 0;
		overflow: hidden;
	}

	.final .lead {
		color: color-mix(in srgb, var(--cream) 86%, var(--sky));
	}

	.osrow {
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		gap: 12px;
		margin: 30px 0 0;
		padding: 0;
		list-style: none;
	}

	.os {
		min-height: 84px;
		height: 100%;
		border-radius: 14px;
		border: 1.5px solid color-mix(in srgb, var(--cream) 40%, transparent);
		background: color-mix(in srgb, var(--cream) 8%, transparent);
		color: var(--cream);
		font: 600 18px var(--text);
		text-decoration: none;
		display: grid;
		place-content: center;
		justify-items: center;
		gap: 2px;
		padding: 10px;
		text-align: center;
	}

	a.os:hover {
		background: color-mix(in srgb, var(--cream) 16%, transparent);
	}

	/* not a button: nothing to press until the download exists */
	.os.soon {
		border-style: dashed;
		background: transparent;
		color: color-mix(in srgb, var(--cream) 88%, var(--sky));
	}

	.os small {
		font-weight: 500;
		font-size: 13px;
		opacity: 0.85;
	}

	/* the ridge runs edge to edge, past the section's side padding */
	.ridge {
		display: block;
		width: calc(
			100% + max(5vw, 16px, env(safe-area-inset-left, 0px)) + max(5vw, 16px, env(safe-area-inset-right, 0px))
		);
		height: clamp(90px, 12vw, 170px);
		margin-top: 44px;
		margin-left: calc(-1 * max(5vw, 16px, env(safe-area-inset-left, 0px)));
		margin-right: calc(-1 * max(5vw, 16px, env(safe-area-inset-right, 0px)));
	}

	@media (max-width: 900px) {
		.osrow {
			grid-template-columns: repeat(3, minmax(0, 1fr));
		}
	}

	@media (max-width: 600px) {
		.osrow {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}
</style>
