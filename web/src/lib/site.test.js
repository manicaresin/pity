// Run with: npm test
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { parseSites, toDomain } from './domains.js';
import { SITE, FAQ, MESSAGES, PLATFORMS, AVAILABLE, CTA_LABEL } from './content.js';

test('same parsing as the Rust engine test (custom.rs)', () => {
	const p = parseSites(
		'https://www.Site-One.com/watch?v=1, site-two.net\n*.three.org; http://user@four.io:8080/x  site-two.net  nonsense  192.168.1.1'
	);
	assert.deepEqual(p.sites, ['site-one.com', 'site-two.net', 'three.org', 'four.io']);
	assert.deepEqual(p.rejected, ['nonsense', '192.168.1.1']);
});

test('rejects things that are not web addresses', () => {
	for (const bad of ['', 'localhost', 'a..b.com', 'exa mple.com', 'ünï.com', '<script>.com']) {
		assert.equal(toDomain(bad), null, bad);
	}
});

test('search snippet fits: title ≤ 60, description ≤ 160 characters', () => {
	assert.ok(SITE.title.length <= 60, `title is ${SITE.title.length}`);
	assert.ok(SITE.description.length <= 160, `description is ${SITE.description.length}`);
	assert.ok(SITE.description.length >= 110, 'description too short to be useful');
});

test('content is complete', () => {
	assert.equal(MESSAGES.length, 8, 'one message for day 0 through day 7');
	assert.ok(FAQ.every((f) => f.q.endsWith('?') && f.a.length > 40));
});

test('no Install promise without a real download', () => {
	for (const p of PLATFORMS) {
		assert.ok(p.download === null || /^https:\/\/\S+$/.test(p.download), `${p.name}: download must be null or an https link`);
	}
	assert.equal(CTA_LABEL, AVAILABLE.length ? 'Install' : 'Coming soon');
	const asked = FAQ.some((f) => f.q === 'When can I download Pitypleasure?');
	assert.equal(asked, AVAILABLE.length < PLATFORMS.length, 'release-date question shown only while something is missing');
});
