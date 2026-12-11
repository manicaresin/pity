// Turns whatever a person types into clean site names.
// Same rules as the Rust engine (core/src/custom.rs), so the website demo
// and the real app understand input identically.

/**
 * @param {string} raw one piece of input: a link, a domain or a *.wildcard
 * @returns {string | null} the domain to block, or null if it is not a web address
 */
export function toDomain(raw) {
	let s = raw.trim();
	const scheme = s.indexOf('://');
	if (scheme >= 0) s = s.slice(scheme + 3);
	s = s.split(/[/?#]/)[0];
	const at = s.lastIndexOf('@');
	if (at >= 0) s = s.slice(at + 1);
	s = s
		.split(':')[0]
		.replace(/^\*\./, '')
		.replace(/\.+$/, '')
		.toLowerCase();
	if (!s || s.length > 253) return null;
	if (!s.split('.').every((l) => l && l.length <= 63 && /^[a-z0-9_-]+$/.test(l))) return null;
	if (s.startsWith('www.')) s = s.slice(4);
	if (!s.includes('.') || s.split('.').every((l) => /^\d+$/.test(l))) return null;
	return s;
}

/**
 * Split input on spaces, commas, semicolons and new lines.
 * @param {string} input
 * @returns {{ sites: string[], rejected: string[] }}
 */
export function parseSites(input) {
	/** @type {string[]} */
	const sites = [];
	/** @type {string[]} */
	const rejected = [];
	for (const piece of input.split(/[\s,;]+/).filter(Boolean)) {
		const d = toDomain(piece);
		if (!d) rejected.push(piece);
		else if (!sites.includes(d)) sites.push(d);
	}
	return { sites, rejected };
}
