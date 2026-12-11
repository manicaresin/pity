import { SITE } from '#lib/content.js';

export const prerender = true;

export function GET() {
	const body = `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
	<url><loc>${SITE.url}/</loc><lastmod>${SITE.updated}</lastmod></url>
</urlset>
`;
	return new Response(body, { headers: { 'Content-Type': 'application/xml' } });
}
