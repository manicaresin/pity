// Copies the built site from web/dist to ./dist (dotfiles included, so
// .catalyst/slate-config.toml comes along). Plain Node, works on any OS.
import { cpSync, existsSync, rmSync } from 'node:fs';

if (!existsSync('web/dist/index.html')) {
	console.error('web/dist/index.html is missing: the website build did not finish.');
	process.exit(1);
}
rmSync('dist', { recursive: true, force: true });
cpSync('web/dist', 'dist', { recursive: true });
console.log('Copied web/dist to dist');
