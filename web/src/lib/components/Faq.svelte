<script>
	import { FAQ } from '#lib/content.js';
</script>

<section class="band flush" id="faq" aria-labelledby="faq-title">
	<div class="wrap grid">
		<div>
			<h2 id="faq-title">Questions people ask</h2>
			<p class="lead">Asked quietly, answered plainly.</p>
		</div>
		<div>
			{#each FAQ as f, i (f.q)}
				<details open={i === 0}>
					<summary><h3>{f.q}</h3></summary>
					<p>{f.a}</p>
				</details>
			{/each}
		</div>
	</div>
</section>

<style>
	.grid {
		display: grid;
		grid-template-columns: minmax(0, 0.8fr) minmax(0, 1.2fr);
		gap: 48px;
	}

	details {
		border-bottom: 1px solid var(--line);
		padding: 4px 0;
	}

	summary {
		cursor: pointer;
		padding: 16px 0;
		min-height: 44px;
	}

	/* question headings help search engines, but read as plain questions */
	summary h3 {
		display: inline;
		font: 600 19px/1.4 var(--text);
		letter-spacing: 0;
	}

	details p {
		color: var(--soft);
		padding-bottom: 18px;
		max-width: 64ch;
	}

	@media (max-width: 900px) {
		.grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
