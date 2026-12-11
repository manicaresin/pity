<script>
	import Logo from './Logo.svelte';
	import { CTA_LABEL } from '#lib/content.js';

	const links = [
		['#how', 'How it works'],
		['#promise', 'The 7-day promise'],
		['#mylist', 'Your list'],
		['#devices', 'Devices'],
		['#families', 'Families'],
		['#faq', 'Questions']
	];
</script>

<header class="hero">
	<nav aria-label="Main">
		<a class="logo" href="/" aria-label="Pitypleasure home"><Logo size={34} />Pitypleasure</a>
		<div class="links">
			{#each links as [href, label] (href)}<a {href}>{label}</a>{/each}
		</div>
		<a class="btn gold" href="#get">{CTA_LABEL}</a>
	</nav>
	<div class="intro">
		<h1>Choose your freedom once. We'll guard it on the hard nights.</h1>
		<div class="side">
			<p>
				One install blocks pornography across your whole device, for every user. And when temptation asks
				you to remove it, Pitypleasure asks you, kindly, to wait seven days first.
			</p>
			<div class="cta">
				<a class="btn gold" href="#get">{CTA_LABEL}</a>
				<a class="btn ghost" href="#promise">See the 7-day promise</a>
			</div>
			<p class="trust">Free on every device. Your choice, never forced. Nothing you browse leaves your device.</p>
		</div>
	</div>
	<div
		class="scene"
		role="img"
		aria-label="Painting of a Himalayan monastery on a green hillside below snow peaks, with prayer flags strung to a wooden pole"
	></div>
</header>

<style>
	.hero {
		background: var(--sky) url('/hero.webp') 30% 100% / cover no-repeat;
		color: var(--cream);
		position: relative;
		isolation: isolate;
	}

	/* the painting's own sky, deepened behind the words so they stay readable */
	.hero::before {
		content: '';
		position: absolute;
		inset: 0;
		z-index: -1;
		background:
			linear-gradient(
				180deg,
				color-mix(in srgb, var(--sky) 96%, transparent) 0%,
				color-mix(in srgb, var(--sky) 90%, transparent) 42%,
				transparent 66%
			),
			linear-gradient(var(--shade), var(--shade));
	}

	nav {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		flex-wrap: wrap;
		padding: 18px max(5vw, 16px);
		max-width: calc(1240px + 10vw);
		margin-inline: auto;
	}

	.logo {
		display: flex;
		align-items: center;
		gap: 10px;
		font: 650 22px var(--display);
		text-decoration: none;
		color: var(--cream);
	}

	.links {
		display: flex;
		gap: 4px 22px;
		flex-wrap: wrap;
		font-weight: 500;
		font-size: 15px;
	}

	.links a {
		text-decoration: none;
		opacity: 0.88;
		padding: 10px 0;
	}

	.links a:hover {
		opacity: 1;
		text-decoration: underline;
		text-underline-offset: 4px;
	}

	.intro {
		display: grid;
		grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr);
		gap: 24px 56px;
		align-items: end;
		max-width: 1240px;
		margin: clamp(16px, 4vw, 48px) auto 0;
		padding-inline: max(5vw, 16px);
	}

	h1 {
		font-size: clamp(40px, 5.6vw, 70px);
	}

	h1,
	.side p {
		text-shadow: 0 1px 14px color-mix(in srgb, var(--sky) 70%, transparent);
	}

	.side > p:first-child {
		font-size: 19px;
		opacity: 0.94;
		margin-bottom: 22px;
	}

	.cta {
		display: flex;
		gap: 12px;
		flex-wrap: wrap;
	}

	.trust {
		margin-top: 16px;
		font-size: 15px;
		opacity: 0.92;
	}

	.scene {
		height: clamp(300px, 40vw, 540px);
	}

	@media (max-width: 900px) {
		.intro {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	/* phone: title, then the painting, then the words and buttons */
	@media (max-width: 600px) {
		.hero {
			display: flex;
			flex-direction: column;
			background-image: none;
		}

		.links {
			display: none;
		}

		nav .btn {
			min-height: 44px;
			padding: 0 16px;
			font-size: 15px;
		}

		.intro {
			display: contents;
		}

		h1 {
			order: 1;
			padding: 4px 16px 0;
		}

		.scene {
			order: 2;
			height: 260px;
			margin-top: 16px;
			background: url('/hero-960.webp') 18% 80% / cover no-repeat;
		}

		.side {
			order: 3;
			padding: 22px 16px 36px;
		}

		.side > p:first-child {
			font-size: 17px;
		}
	}
</style>
