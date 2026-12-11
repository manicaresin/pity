<script>
	import { PLATFORMS } from '#lib/content.js';

	let note = $state('Signed downloads will appear here when each build is ready.');
</script>

<section class="band final" id="get" aria-labelledby="get-title">
	<div class="wrap">
		<h2 id="get-title">Take the first step tonight.</h2>
		<p class="lead">Free on every device. Pick yours and press Install. You'll be protected within a minute, and you'll never be judged.</p>
		<div class="osrow">
			{#each PLATFORMS as p (p.name)}
				<button
					class="os"
					type="button"
					aria-label="Install for {p.os}"
					onclick={() =>
						(note = `The ${p.name} build is on its way. Signed downloads will appear here when it is ready.`)}
					>Install<small>{p.os}</small></button
				>
			{/each}
		</div>
		<p class="note" aria-live="polite">{note}</p>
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
		margin-top: 30px;
	}

	.os {
		min-height: 84px;
		border-radius: 14px;
		border: 1.5px solid color-mix(in srgb, var(--cream) 40%, transparent);
		background: color-mix(in srgb, var(--cream) 8%, transparent);
		color: var(--cream);
		font: 600 18px var(--text);
		cursor: pointer;
		display: grid;
		place-items: center;
		gap: 2px;
		padding: 10px;
	}

	.os small {
		font-weight: 500;
		font-size: 13px;
		opacity: 0.85;
	}

	.os:hover {
		background: color-mix(in srgb, var(--cream) 16%, transparent);
	}

	.note {
		color: inherit;
		opacity: 0.85;
	}

	.ridge {
		display: block;
		width: 100%;
		height: clamp(90px, 12vw, 170px);
		margin-top: 44px;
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
