<script>
	// Fonts are bundled with the site: no request to Google, in keeping with
	// "nothing you do leaves your device".
	import '@fontsource-variable/fraunces/opsz.css';
	import '@fontsource/figtree/400.css';
	import '@fontsource/figtree/500.css';
	import '@fontsource/figtree/600.css';
	import '@fontsource/figtree/700.css';
	import '../app.css';

	let { children } = $props();
</script>

{@render children()}
