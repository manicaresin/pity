<script>
	import { page } from '$app/state';
</script>

<svelte:head>
	<title>Page not found | Pitypleasure</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<main class="band">
	<div class="wrap">
		<h1>{page.status === 404 ? 'This path leads nowhere.' : 'Something went wrong.'}</h1>
		<p class="lead">Let's walk you back to the start. Nothing is lost.</p>
		<p><a class="btn solid" href="/">Go to the home page</a></p>
	</div>
</main>

<style>
	main {
		min-height: 70vh;
		display: grid;
		align-items: center;
		background: var(--sky);
		color: var(--cream);
	}

	h1 {
		font-size: clamp(36px, 5vw, 56px);
	}

	.lead {
		color: color-mix(in srgb, var(--cream) 86%, var(--sky));
		margin-bottom: 24px;
	}

	.btn.solid {
		background: var(--saffron);
		color: #1d1405;
	}
</style>
