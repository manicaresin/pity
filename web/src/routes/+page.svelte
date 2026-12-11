<script>
	import { SITE, FAQ, PLATFORMS, AVAILABLE } from '#lib/content.js';
	import Hero from '#lib/components/Hero.svelte';
	import Steps from '#lib/components/Steps.svelte';
	import PromiseDemo from '#lib/components/PromiseDemo.svelte';
	import BlockList from '#lib/components/BlockList.svelte';
	import Devices from '#lib/components/Devices.svelte';
	import Families from '#lib/components/Families.svelte';
	import Faq from '#lib/components/Faq.svelte';
	import Install from '#lib/components/Install.svelte';

	const url = `${SITE.url}/`;
	const image = `${SITE.url}${SITE.ogImage}`;

	// Structured data: who makes it, what the app is, and the questions answered on this page.
	// Every value comes from content.js, the same text visitors read. The app is free.
	// The $0 offer and download links appear only once a download really exists,
	// and only for those platforms. No ratings are claimed because none exist yet.
	const schema = {
		'@context': 'https://schema.org',
		'@graph': [
			{
				'@type': 'Organization',
				'@id': `${SITE.url}/#org`,
				name: SITE.name,
				url,
				logo: { '@type': 'ImageObject', url: `${SITE.url}/icon-512.png`, width: 512, height: 512 }
			},
			{
				'@type': 'WebSite',
				'@id': `${SITE.url}/#website`,
				url,
				name: SITE.name,
				description: SITE.description,
				inLanguage: 'en',
				publisher: { '@id': `${SITE.url}/#org` }
			},
			{
				'@type': 'WebPage',
				'@id': `${SITE.url}/#webpage`,
				url,
				name: SITE.title,
				description: SITE.description,
				inLanguage: 'en',
				dateModified: SITE.updated,
				isPartOf: { '@id': `${SITE.url}/#website` },
				about: { '@id': `${SITE.url}/#app` },
				primaryImageOfPage: { '@type': 'ImageObject', url: image, width: 1200, height: 630 }
			},
			{
				'@type': 'SoftwareApplication',
				'@id': `${SITE.url}/#app`,
				name: SITE.name,
				url,
				image,
				description: SITE.description,
				applicationCategory: 'SecurityApplication',
				isAccessibleForFree: true,
				...(AVAILABLE.length && {
					downloadUrl: AVAILABLE.map((p) => p.download),
					offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD', url: `${SITE.url}/#get` }
				}),
				operatingSystem: PLATFORMS.map((p) => p.os).join(', '),
				featureList: [
					'Blocks pornography system-wide, in every browser and app',
					'Covers every user account on the device, including new ones',
					'Forces SafeSearch on Google, Bing, DuckDuckGo and YouTube',
					'Add your own sites to a block list for every user',
					'Removal and unblocking wait 7 days, with a caring message each day',
					'No browsing history is kept or sent anywhere'
				],
				publisher: { '@id': `${SITE.url}/#org` }
			},
			{
				'@type': 'FAQPage',
				'@id': `${SITE.url}/#faq`,
				mainEntity: FAQ.map((f) => ({
					'@type': 'Question',
					name: f.q,
					acceptedAnswer: { '@type': 'Answer', text: f.a }
				}))
			}
		]
	};
	// "<" is escaped so no text inside the data can ever close the script tag.
	const jsonLd = `<script type="application/ld+json">${JSON.stringify(schema).replace(/</g, '\\u003c')}</` + `script>`;
</script>

<svelte:head>
	<title>{SITE.title}</title>
	<meta name="description" content={SITE.description} />
	<link rel="canonical" href={url} />
	<meta name="robots" content="index, follow, max-image-preview:large" />
	<meta name="theme-color" content={SITE.themeColor} />

	<meta property="og:type" content="website" />
	<meta property="og:site_name" content={SITE.name} />
	<meta property="og:locale" content="en_US" />
	<meta property="og:url" content={url} />
	<meta property="og:title" content={SITE.title} />
	<meta property="og:description" content={SITE.description} />
	<meta property="og:image" content={image} />
	<meta property="og:image:type" content="image/jpeg" />
	<meta property="og:image:width" content="1200" />
	<meta property="og:image:height" content="630" />
	<meta property="og:image:alt" content={SITE.ogImageAlt} />

	<meta name="twitter:card" content="summary_large_image" />
	<meta name="twitter:title" content={SITE.title} />
	<meta name="twitter:description" content={SITE.description} />
	<meta name="twitter:image" content={image} />
	<meta name="twitter:image:alt" content={SITE.ogImageAlt} />

	<!-- the hero painting is the largest thing on screen: fetch the right size early -->
	<link rel="preload" as="image" href="/hero.webp" type="image/webp" media="(min-width: 601px)" fetchpriority="high" />
	<link rel="preload" as="image" href="/hero-960.webp" type="image/webp" media="(max-width: 600px)" fetchpriority="high" />

	{@html jsonLd}
</svelte:head>

<Hero />
<main>
	<Steps />
	<PromiseDemo />
	<BlockList />
	<Devices />
	<Families />
	<Faq />
	<Install />
</main>

<footer class="band">
	<div class="wrap">
		<span>Pitypleasure.com. A shield you choose.</span>
		<span class="links">
			<a href="#how">How it works</a>
			<a href="#promise">7-day promise</a>
			<a href="#faq">Questions</a>
			<a href="/llms.txt">For AI assistants</a>
		</span>
	</div>
</footer>

<style>
	footer {
		background: var(--pine);
		color: var(--cream);
		font-size: 15px;
		padding-block: 28px;
	}

	footer .wrap {
		display: flex;
		justify-content: space-between;
		gap: 16px;
		flex-wrap: wrap;
	}

	.links {
		display: flex;
		gap: 4px 18px;
		flex-wrap: wrap;
	}

	footer a {
		opacity: 0.85;
		text-decoration: none;
		padding-block: 10px;
	}

	footer a:hover {
		opacity: 1;
		text-decoration: underline;
	}
</style>
