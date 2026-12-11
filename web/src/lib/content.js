// One source of truth. The page, the FAQ schema, /llms.txt and the sitemap
// all read from here, so what search engines and AI assistants are told
// is always exactly what visitors see.

export const SITE = {
	name: 'Pitypleasure',
	url: 'https://pitypleasure.com',
	// 60 characters or fewer, so Google shows it whole (checked by the test).
	title: 'Pitypleasure: Free Porn Blocker for Every Device and User',
	// 160 characters or fewer (checked by the test).
	description:
		'Free porn blocker for Windows, Mac, Linux, Android, iPhone and iPad. One install covers every browser, app and user. Removal waits 7 kind days. Private.',
	ogImage: '/og.jpg',
	ogImageAlt:
		'Pitypleasure: a Himalayan monastery below snow peaks with prayer flags, and the words "Choose your freedom once."',
	themeColor: '#1e4c72',
	updated: '2026-12-11'
};

/** Traditional prayer-flag order: blue, white, red, green, yellow. */
export const FLAG_COLORS = ['#2c5f8f', '#f1e6cf', '#d54a23', '#4f7a3a', '#d39623'];
/** The 7 days in the promise demo (white is left out so a filled day never looks empty). */
export const WEEK_COLORS = ['#2c5f8f', '#d54a23', '#4f7a3a', '#d39623', '#2c5f8f', '#d54a23', '#4f7a3a'];

/** Same words as core/src/solace.rs, one per day of the wait. */
export const MESSAGES = [
	"It's okay. Wanting this right now doesn't make you weak. It makes you human. The feeling is strongest at the start, and it passes. Breathe slowly with me for one minute. Your 7 days start now, and you can choose to stay at any moment.",
	"One day. You've already carried this feeling longer than it wanted you to. Drink some water, step outside, text someone you like. I'm still here.",
	"Two days. Your mind is learning that the urge comes and goes on its own. You don't have to fight it, only let it pass by like weather.",
	'Three days. Notice what tends to come before the urge: tired, lonely, bored, stressed. Those needs are real. They deserve real care: sleep, food, a friend, a walk.',
	'Four days. If you slipped somewhere along the way, nothing is ruined. You are not starting from zero; you are starting from experience.',
	"Five days. Look how far you've come. The person who installed me wanted this freedom. That person is still you.",
	'Six days. Tomorrow you may remove me if you still want to. Whatever you choose, you proved something this week: you can wait, and the wave does pass.',
	"Seven days. The choice is yours now, fully. If you'd like to stay protected, I'll keep guarding quietly. If you go, go gently, and know you can come back any time."
];

export const PLATFORMS = [
	{
		name: 'Windows',
		os: 'Windows 10 and 11',
		guards: 'A protected system service filters every web address lookup and blocks other ways around it',
		covers: 'Every account, including new ones',
		limit: 'An administrator can reinstall Windows',
		// Paste the signed download link here when this build is ready. null = coming soon.
		download: null
	},
	{
		name: 'macOS',
		os: 'macOS 13 and later',
		guards: 'An Apple-approved network extension',
		covers: 'Every account',
		limit: 'An admin can delete apps; strongest with a family profile',
		// Paste the signed download link here when this build is ready. null = coming soon.
		download: null
	},
	{
		name: 'Linux',
		os: 'Linux .deb, .rpm',
		guards: 'A root service with firewall rules',
		covers: 'Every account',
		limit: 'Root can change anything',
		// Paste the signed download link here when this build is ready. null = coming soon.
		download: null
	},
	{
		name: 'Android',
		os: 'Android 8 and later',
		guards: 'An always-on private filter, with device admin protection',
		covers: "The profile it's in; the whole phone in family mode",
		limit: 'Outside family mode, settings can switch it off',
		// Paste the signed download link here when this build is ready. null = coming soon.
		download: null
	},
	{
		name: 'iPhone',
		os: 'iPhone, iOS 16+',
		guards: "Apple's Screen Time controls plus our filter",
		covers: 'The phone',
		limit: 'Strongest when a trusted friend or parent holds the Screen Time passcode',
		// Paste the signed download link here when this build is ready. null = coming soon.
		download: null
	},
	{
		name: 'iPad',
		os: 'iPad, iPadOS 16+',
		guards: 'The same as iPhone',
		covers: 'The iPad',
		limit: 'The same as iPhone',
		// Paste the signed download link here when this build is ready. null = coming soon.
		download: null
	}
];

/** Platforms whose signed download exists. Drives every Install button and claim on the site. */
export const AVAILABLE = PLATFORMS.filter((p) => p.download);
export const CTA_LABEL = AVAILABLE.length ? 'Install' : 'Coming soon';

export const FAQ = [
	{
		q: 'Is Pitypleasure free?',
		a: 'Yes. Pitypleasure is free to download and use on every device: Windows, macOS, Linux, Android, iPhone and iPad.'
	},
	...(AVAILABLE.length < PLATFORMS.length
		? [
				{
					q: 'When can I download Pitypleasure?',
					a: AVAILABLE.length
						? `It is available now for ${AVAILABLE.map((p) => p.name).join(', ')}. The other apps are in development, and each download will appear on this site as soon as it is ready.`
						: 'The apps are in development and not downloadable yet. Each download will appear on this site as soon as it is ready, free on every device.'
				}
			]
		: []),
	{
		q: 'How do I block porn on every browser and app at once?',
		a: 'Install Pitypleasure once. It filters at the place your device looks up web addresses, underneath every browser and app, so Chrome, Safari, Firefox, Edge, private windows and apps are all covered without add-ons.'
	},
	{
		q: 'Can I really never uninstall it?',
		a: 'You can. When you ask, a 7-day wait begins, with a caring message each day. After seven days the remove button opens. On a child’s device in family mode, the parent’s approval is needed too.'
	},
	{
		q: 'Does Pitypleasure see what I browse?',
		a: 'No. Each web address is checked against the blocklist on your own device and then forgotten. There is no history, no account and no report sent anywhere.'
	},
	{
		q: 'Can I block other sites too, like social or gaming sites?',
		a: 'Yes. Add any site to your own list. It’s blocked at once for every user, in every browser and app. Unblocking a site later takes seven days, the same as removing the app.'
	},
	{
		q: 'What if I slip while it’s installed?',
		a: 'Nothing is ruined, and you are not starting from zero. Pitypleasure never scolds. It just keeps guarding, and you keep going.'
	},
	{
		q: 'What about VPNs or private DNS?',
		a: 'Pitypleasure blocks the encrypted DNS services browsers use to get around filters, and turns off Firefox’s built-in one using the signal Mozilla provides. On Android it holds the phone’s single VPN slot. On computers, a separate VPN app could still get around it, so family mode can block installing new software.'
	},
	{
		q: 'Will it slow my device down?',
		a: 'A lookup checks one short list entry per part of the web address, no matter how big the list is. That takes microseconds, far less than the network itself.'
	},
	{
		q: 'Is this forcing anyone?',
		a: 'No. You install it because you choose to, the same way someone chooses a nicotine patch. Parents choose it for their children’s devices, as they choose a car seat.'
	}
];

export const PROMISES = [
	['Private by design.', 'Web addresses are checked on your device and then forgotten.'],
	['Fails safe.', 'If something breaks, protection stays on.'],
	[
		'Large lists, kept fresh.',
		'They’re combined with SafeSearch, and with blocking the encrypted DNS services browsers use to get around filters.'
	],
	['Kindness.', 'Every word you’ll see is written to support you, never to judge.']
];

export const LIMITS = [
	['Every site, forever.', 'New sites appear every day. Lists catch most of them, but not all.'],
	['Impossible to remove.', 'The owner of a device can always reset it. We make the hard moment pass first.'],
	[
		'A cure on its own.',
		'Blocking gives you room. Sleep, friends, purpose and, when needed, a counsellor do the healing.'
	]
];
