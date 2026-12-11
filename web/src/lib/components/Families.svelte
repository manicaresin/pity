<script>
	import { PROMISES, LIMITS } from '#lib/content.js';
</script>

<section class="band flush" id="families" aria-labelledby="families-title">
	<div class="wrap">
		<h2 id="families-title">For you, and for the people you love</h2>
		<div class="three">
			<article class="card">
				<h3>For yourself</h3>
				<p>
					You install it and you hold the choice. If you'd like extra strength, give a trusted friend the release
					key or your Screen Time passcode. They don't see anything you do. They only hold the key.
				</p>
			</article>
			<article class="card">
				<h3>For your children</h3>
				<p>
					Install it on your child's device in family mode. Removal needs your approval, not just seven days. It
					protects them without anyone reading their messages or watching their screen.
				</p>
			</article>
			<article class="card rule">
				<h3>Never for watching anyone</h3>
				<p>
					Pitypleasure always shows its icon and a notice that it's protecting the device. It keeps no browsing
					history and reports nothing to anyone. It's a shield you choose, not a camera.
				</p>
			</article>
		</div>
	</div>
</section>

<section class="band flush" aria-labelledby="honest-title">
	<div class="wrap">
		<h2 id="honest-title">What we promise, and what no app can</h2>
		<div class="honest">
			<div class="card">
				<h3>We promise</h3>
				<ul>
					{#each PROMISES as [b, t] (b)}<li><strong>{b}</strong> {t}</li>{/each}
				</ul>
			</div>
			<div class="card">
				<h3>No app can honestly promise</h3>
				<ul>
					{#each LIMITS as [b, t] (b)}<li><strong>{b}</strong> {t}</li>{/each}
				</ul>
			</div>
		</div>
	</div>
</section>

<style>
	.three {
		display: grid;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 24px;
		margin-top: 36px;
	}

	.rule {
		background: color-mix(in srgb, var(--red) 10%, var(--card));
		border-color: color-mix(in srgb, var(--red) 35%, var(--line));
	}

	.honest {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 24px;
		margin-top: 36px;
	}

	ul {
		margin: 14px 0 0;
		padding-left: 20px;
		display: grid;
		gap: 10px;
		color: var(--soft);
	}

	strong {
		color: var(--ink);
	}

	@media (max-width: 900px) {
		.three,
		.honest {
			grid-template-columns: minmax(0, 1fr);
		}
	}
</style>
