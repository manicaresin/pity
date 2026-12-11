import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

// SvelteKit 3 reads its config here (svelte.config.js is no longer used).
// Every page is prerendered to plain HTML, so Catalyst Slate only serves files:
// fastest for visitors, fully readable by search engines, nothing to run or patch.
export default defineConfig({
	plugins: [
		sveltekit({
			adapter: adapter({ pages: 'build', assets: 'build', fallback: '404.html', precompress: false, strict: true }),
			prerender: { handleHttpError: 'fail', handleMissingId: 'fail' }
		})
	]
});
