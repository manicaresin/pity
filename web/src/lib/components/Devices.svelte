<script>
	import { PLATFORMS } from '#lib/content.js';

	const heads = ['Device', 'How it guards', 'Who it covers', 'Honest limit'];
</script>

<section class="band" id="devices" aria-labelledby="devices-title">
	<div class="wrap">
		<h2 id="devices-title">Every device you own. One engine underneath.</h2>
		<p class="lead">
			The blocking engine is written once in Rust, a fast and memory-safe language, and runs on every platform. A
			small native layer connects it to each operating system's own filter. Here is what each system allows,
			without exaggeration.
		</p>
		<div class="tablewrap">
			<table>
				<thead><tr>{#each heads as h (h)}<th scope="col">{h}</th>{/each}</tr></thead>
				<tbody>
					{#each PLATFORMS as p (p.name)}
						<tr>
							<th scope="row" data-l={heads[0]}>{p.name}</th>
							<td data-l={heads[1]}>{p.guards}</td>
							<td data-l={heads[2]}>{p.covers}</td>
							<td data-l={heads[3]}>{p.limit}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<p class="fine">
			No operating system lets an app make itself impossible for its owner to remove, and that's a good thing:
			such an app would be dangerous in the wrong hands. Pitypleasure makes removal slow and kind, which is what
			helps in the moment that matters.
		</p>
	</div>
</section>

<style>
	.tablewrap {
		overflow-x: auto;
		margin-top: 36px;
		border: 1px solid var(--line);
		border-radius: 18px;
		background: var(--card);
	}

	table {
		border-collapse: collapse;
		width: 100%;
		font-size: 16px;
	}

	th,
	td {
		text-align: left;
		vertical-align: top;
		padding: 16px 18px;
		border-bottom: 1px solid var(--line);
	}

	thead th {
		font-size: 14px;
		color: var(--soft);
		font-weight: 600;
	}

	tbody th {
		font-weight: 700;
		white-space: nowrap;
	}

	tr:last-child > * {
		border-bottom: 0;
	}

	td:last-child {
		color: var(--soft);
	}

	.fine {
		font-size: 14px;
		color: var(--soft);
		margin-top: 14px;
	}

	/* phone: each device becomes a labelled card, every column still shown */
	@media (max-width: 600px) {
		table {
			font-size: 14px;
		}

		thead {
			display: none;
		}

		tr {
			display: grid;
			padding: 14px;
			border-bottom: 1px solid var(--line);
		}

		tr:last-child {
			border-bottom: 0;
		}

		th,
		td {
			display: grid;
			grid-template-columns: 7.5em minmax(0, 1fr);
			gap: 10px;
			border: 0;
			padding: 3px 0;
			white-space: normal;
		}

		tbody th::before,
		td::before {
			content: attr(data-l);
			color: var(--soft);
			font-weight: 500;
		}
	}
</style>
