<script>
	import { MESSAGES, WEEK_COLORS } from '#lib/content.js';

	let day = $state(0);
	let note = $state('');
	const left = $derived(7 - day);
</script>

<section class="band promise" id="promise" aria-labelledby="promise-title">
	<div class="wrap grid">
		<div>
			<h2 id="promise-title">If you can wait seven days, you can wait one more.</h2>
			<p class="lead">
				Urges rise, peak and fade. The hardest part is the first hour, often when you're tired, lonely or
				stressed. The 7-day promise stands between that hour and a decision you'd regret.
			</p>
			<ul class="plist">
				<li>No shame and no lectures. Only the words a caring parent or teacher would say.</li>
				<li>Choosing to stay is always one tap away, and it resets the wait.</li>
				<li>
					Changing the clock doesn't skip the wait. Time is counted while your device is running, and sleep
					counts too.
				</li>
				<li>After seven days, the choice is fully yours. We let you go gently.</li>
			</ul>
		</div>
		<div class="device" role="group" aria-labelledby="dtitle">
			<div class="bar"><i></i><i></i><i></i><span id="dtitle">Pitypleasure: remove?</span></div>
			<div class="dbody">
				<div class="flags" aria-hidden="true">
					{#each WEEK_COLORS as c, i (i)}
						<div class="flag" class:on={i < day} style:background={i < day ? c : null}></div>
					{/each}
				</div>
				<div class="daylabel">
					<span>Day {day} of 7</span>
					<span>{left === 0 ? 'Your choice is open' : `Opens in ${left} ${left === 1 ? 'day' : 'days'}`}</span>
				</div>
				<p class="msg" aria-live="polite">{MESSAGES[day]}</p>
				<div class="acts">
					<button
						class="btn solid"
						type="button"
						onclick={() => {
							day = 0;
							note = 'You chose to stay. That was a brave, quiet choice. The wait is cleared.';
						}}>Stay protected</button
					>
					<button
						class="btn line"
						type="button"
						disabled={day < 7}
						onclick={() => (note = 'This is a demo. In the app, the uninstaller would start now.')}
						>Remove Pitypleasure</button
					>
				</div>
				<p class="note" aria-live="polite">{note}</p>
				<div class="range">
					<label for="day">Try it: move through the week</label>
					<input
						type="range"
						id="day"
						min="0"
						max="7"
						step="1"
						bind:value={day}
						oninput={() => (note = '')}
					/>
				</div>
			</div>
		</div>
	</div>
</section>

<style>
	.promise {
		background: var(--sky);
		color: var(--cream);
	}

	.promise .lead {
		color: color-mix(in srgb, var(--cream) 86%, var(--sky));
	}

	.grid {
		display: grid;
		grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr);
		gap: 48px;
		align-items: center;
	}

	.plist {
		margin: 26px 0 0;
		padding: 0;
		list-style: none;
		display: grid;
		gap: 14px;
	}

	.plist li {
		padding-left: 30px;
		position: relative;
	}

	.plist li::before {
		content: '';
		position: absolute;
		left: 0;
		top: 7px;
		width: 14px;
		height: 18px;
		background: var(--saffron);
		clip-path: polygon(0 0, 100% 0, 100% 100%, 50% 78%, 0 100%);
	}

	.flags {
		display: grid;
		grid-template-columns: repeat(7, minmax(0, 1fr));
		gap: 8px;
		position: relative;
		padding-top: 10px;
	}

	.flags::before {
		content: '';
		position: absolute;
		left: -6px;
		right: -6px;
		top: 10px;
		height: 2px;
		background: var(--soft);
		opacity: 0.45;
	}

	.flag {
		height: 54px;
		border-radius: 0 0 4px 4px;
		background: color-mix(in srgb, var(--ink) 8%, var(--card));
		border: 1px dashed var(--line);
		transition: background 0.4s;
	}

	.flag.on {
		border-style: solid;
		border-color: transparent;
	}

	.daylabel {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		flex-wrap: wrap;
		margin: 20px 0 8px;
		font-weight: 600;
	}

	.daylabel span:last-child {
		color: var(--soft);
		font-weight: 500;
		white-space: nowrap;
	}

	.msg {
		font:
			500 clamp(19px, 2.1vw, 22px) / 1.45 var(--display);
		min-height: 7.4em;
	}

	.acts {
		display: flex;
		gap: 12px;
		flex-wrap: wrap;
		margin-top: 18px;
	}

	.range {
		margin-top: 22px;
		padding-top: 18px;
		border-top: 1px solid var(--line);
	}

	.range label {
		font-size: 14px;
		color: var(--soft);
		display: block;
		margin-bottom: 6px;
	}

	input[type='range'] {
		width: 100%;
		height: 44px;
		accent-color: var(--red);
		background: transparent;
	}

	@media (max-width: 900px) {
		.grid {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (max-width: 600px) {
		.msg {
			min-height: 9em;
		}
	}
</style>
