<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { LayerName, PlaceId, TownRow } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import CardTitle from "../ui/CardTitle.svelte";
  import Icon from "../ui/Icon.svelte";
  import Table from "../ui/Table.svelte";
  import type { Column } from "../ui/table.ts";
  import LayerLegend from "../world/LayerLegend.svelte";
  import PlacePanel from "../world/PlacePanel.svelte";
  import { figure, people } from "../world/text.ts";

  /** A country with its regions, and the municipalities of the region that is open (MAP-03). */
  let { country, region = null }: { country: number; region?: number | null } = $props();
  const m = $derived(i18n.m);
  const views = [
    "politics",
    "economy",
    "demographics",
    "elections",
    "votes",
    "social",
    "infrastructure",
    "moves",
    "areas",
  ] as const;
  type View = (typeof views)[number];
  let view = $state<View>("economy");
  let limits = $state<number[]>([]);
  let found = $state.raw<{ count: number; rows: TownRow[] }>({ count: 0, rows: [] });
  let chosen = $state<PlaceId | null>(null);
  let height = $state(200);
  const info = $derived(game.info?.countries[country]);
  const inside = $derived<PlaceId>(region === null ? { kind: "country", id: country } : { kind: "region", id: region });
  const shown = $derived(chosen ?? inside);
  const layer = $derived(view === "politics" ? null : view);

  $effect(() => {
    game.country = country;
    game.region = region;
    chosen = null;
  });
  $effect(() => {
    const { kind, id } = inside;
    void game.month;
    let old = false;
    void ask("towns", { kind, id, limit: 6000 })
      .then((answer) => !old && (found = answer))
      .catch(() => {});
    return () => (old = true);
  });

  function pick(place: PlaceId) {
    if (place.kind === "country") {
      if (place.id !== country) location.hash = `/country/${place.id}`;
      else location.hash = `/country/${country}`;
    } else if (place.kind === "region") location.hash = `/region/${place.id}`;
    else {
      chosen = place;
      game.town = place.id;
    }
  }
  function open(row: TownRow) {
    if (row.place.kind === "region") location.hash = `/region/${row.place.id}`;
    else {
      chosen = row.place;
      game.town = row.place.id;
    }
  }

  const p = $derived(m.place);
  const number = (
    key: string,
    label: string,
    width: number,
    value: (row: TownRow) => number,
    text: (row: TownRow) => string,
  ) => ({ key, label, width, align: "right", sort: value, text }) satisfies Column<TownRow>;
  const columns = $derived<Column<TownRow>[]>([
    {
      key: "name",
      label: p.name,
      width: 26,
      text: (row) => row.place.name,
      sort: (row) => row.place.name,
      tone: (row) => (shown.kind === row.place.kind && shown.id === row.place.id ? "you" : undefined),
    },
    { key: "leader", label: p.government, width: 24, text: (row) => row.leader?.name ?? "" },
    number(
      "people",
      p.figures.population,
      13,
      (row) => row.people,
      (row) => people(row.people),
    ),
    number(
      "gdp",
      p.figures.gdp,
      14,
      (row) => row.gdp,
      (row) => figure("gdp", row.gdp),
    ),
    number(
      "unemployment",
      p.figures.unemployment,
      12,
      (row) => row.unemployment,
      (row) => figure("unemployment", row.unemployment < 0 ? null : row.unemployment),
    ),
    number(
      "development",
      p.figures.development,
      11,
      (row) => row.development,
      (row) => (row.people ? figure("development", row.development) : ""),
    ),
  ]);
  const title = $derived(region === null ? game.countryName(country) : (game.info?.regions[region]?.[0] ?? ""));
</script>

{#if info}
  <aside>
    <div class="stack">
      <span class="t-caption muted">
        <a href="#/world">{m.world.title}</a> / {p.continents[info.continent as keyof typeof p.continents]}
        {#if region !== null}/ <a href="#/country/{country}">{game.countryName(country)}</a>{/if}
      </span>
      <h1 class="t-title">{title}</h1>
    </div>
    <CardTitle title={m.world.layers} small />
    <div class="layers" role="radiogroup" aria-label={m.world.layers}>
      {#each views as one (one)}
        <button type="button" role="radio" class="t-row" aria-checked={view === one} onclick={() => (view = one)}>
          <Icon name={one === "areas" ? "environment" : one} size={18} current={view === one} />{m.world.layer[one]}
        </button>
      {/each}
    </div>
    <div class="push"><LayerLegend {layer} {limits} view={world.look} /></div>
  </aside>
  <div class="middle">
    <div class="stage">
      <WorldMap
        label={m.world.map}
        {layer}
        view={world.look}
        focus={inside}
        selected={shown.kind === "town" ? inside : shown}
        onpick={pick}
        onlimits={(answer) => (limits = answer)}
      />
    </div>
    <div class="table" bind:clientHeight={height}>
      <CardTitle
        title={fill(region === null ? p.regions : p.towns, { place: title })}
        note={format().number(found.count)}
        small
      />
      <Table
        label={fill(region === null ? p.regions : p.towns, { place: title })}
        {columns}
        rows={found.rows}
        id={(row) => String(row.place.id)}
        height={Math.max(120, height - 62)}
        onopen={open}
      />
    </div>
  </div>
  <PlacePanel
    place={shown}
    width={480}
    open={shown.kind === "town" || shown.kind === "country" ? shown.kind === "town" : false}
  />
{/if}

<style>
  aside {
    width: 270px;
    flex: none;
    padding: var(--space-16) var(--space-18);
    border-right: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
    overflow-y: auto;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  h1 {
    overflow-wrap: anywhere;
  }

  .layers {
    display: flex;
    flex-direction: column;
  }

  .layers button {
    border: 0;
    border-top: 1px solid var(--line);
    background: none;
    min-height: 43px;
    display: flex;
    align-items: center;
    gap: var(--space-10);
    padding: 0 var(--space-8);
    text-align: left;
    color: var(--body);
  }

  .layers button:hover {
    background: color-mix(in srgb, var(--raised) 45%, transparent);
  }

  .layers button[aria-checked="true"] {
    background: var(--raised);
    color: var(--ink);
    border-radius: var(--radius-tile);
  }

  .push {
    margin-top: auto;
  }

  .middle {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .table {
    flex: none;
    height: 262px;
    padding: var(--space-14) var(--space-18);
    border-top: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    overflow: hidden;
  }

  @media (max-width: 1500px) {
    aside {
      width: 210px;
    }
  }
</style>
