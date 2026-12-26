<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { Answers, EventInfo, LayerName, PlaceId, TownRow } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Mark } from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Chips from "../ui/Chips.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import LayerBar from "../ui/LayerBar.svelte";
  import Panel from "../ui/Panel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import EventList from "../world/EventList.svelte";
  import LayerLegend from "../world/LayerLegend.svelte";
  import { views as looks, type ViewName } from "../map/terrain.ts";
  import { headlines, point, story } from "../world/news.ts";
  import PlacePanel from "../world/PlacePanel.svelte";
  import { address, figure, people, portrait } from "../world/text.ts";

  /** The planet: the map takes most of the screen, and from it one reaches any city (MAP-01). */
  const m = $derived(i18n.m.world);
  const views = [
    ...(["politics", "economy", "demographics", "elections", "social", "infrastructure"] as const),
    ...(["military", "diplomatic", "trade", "energy", "environment", "safety", "logistics"] as const),
  ];
  /** Two layers have the icon of the area where one can act on them. */
  const icons: Partial<Record<LayerName | "politics", string>> = { diplomatic: "diplomacy" };
  type View = (typeof views)[number];
  let view = $state<View>("politics");
  let limits = $state<number[]>([]);
  let events = $state.raw<EventInfo[]>([]);
  let largest = $state.raw<TownRow[]>([]);
  let mine = $state<number | null>(null);
  // The map flies only when somebody asks for a place from outside of it, such as the search.
  const focus = game.selected ? { ...game.selected } : null;
  const layer = $derived(view === "politics" ? null : view);

  const followEvents = follow<EventInfo[]>((found) => (events = found));
  const followLargest = follow<Answers["towns"]>((found) => (largest = found.rows));
  const followMe = follow<Answers["person"]>(
    (me) => (mine = me.country.id),
    () => (mine = null),
  );
  $effect(() => {
    void game.latest;
    if (!game.open) return;
    followEvents("events", () => ask("events", { limit: 24, only: headlines }));
  });
  $effect(() => {
    void game.month;
    if (!game.open) return;
    followLargest("towns", () => ask("towns", { sort: "people", limit: 4 }));
    followMe("me", () => ask("person", { id: null }));
  });

  // The latest story of each place: more than a few pins would hide the map.
  const marks = $derived.by<Mark[]>(() => {
    const seen = new Set<number>();
    const found: Mark[] = [];
    for (const event of events) {
      const at = point(event);
      if (event.kind === 1 || event.kind === 5 || !at || !event.place || seen.has(event.place.id)) continue;
      seen.add(event.place.id);
      const { title, icon, tone } = story(event);
      found.push({
        key: event.id,
        longitude: at[0],
        latitude: at[1],
        icon,
        tone,
        label: title,
        onopen: () => (location.hash = `/news/${event.id}`),
      });
      if (found.length === 6) break;
    }
    return found;
  });

  function pick(place: PlaceId) {
    game.selected = place;
    if (place.kind === "country") game.country = place.id;
    else if (place.kind === "region") [game.country, game.region] = [game.countryOf(place.id), place.id];
    else game.town = place.id;
  }
</script>

<div class="world">
  <div class="stage">
    <WorldMap
      label={m.map}
      {layer}
      view={world.look}
      about={mine}
      {marks}
      {mine}
      {focus}
      selected={game.selected}
      onpick={pick}
      onlimits={(found) => (limits = found)}
    />
    <div class="at title">
      <Panel kind="float">
        <h1 class="t-panel-title">{m.title}</h1>
        <p class="t-caption muted">{format().plural(m.count, game.info?.countries.length ?? 0)}</p>
      </Panel>
    </div>
    <div class="at looks">
      <Panel kind="float">
        <Chips
          label={i18n.m.immersion.views.title}
          options={looks.map((value: ViewName) => ({
            value,
            text: i18n.m.immersion.views[value],
            label: i18n.m.immersion.views[value],
          }))}
          value={world.look}
          onchange={(look) => ([world.look, view] = [look, "politics"])}
        />
      </Panel>
    </div>
    <div class="at legend">
      <Panel kind="float"><LayerLegend {layer} {limits} mine={mine !== null} view={world.look} /></Panel>
    </div>
    <div class="at layers">
      <LayerBar
        label={m.layers}
        layers={views.map((value) => ({ value, label: m.layer[value], icon: icons[value] ?? value }))}
        on={[view]}
        onchange={(on) => (view = on.find((value) => value !== view) ?? "politics")}
      />
    </div>
  </div>
  <div class="desk">
    <section class="events">
      <CardTitle title={m.events} small><a class="t-caption muted" href="#/news">{m.all}</a></CardTitle>
      {#if events.length}<EventList events={events.slice(0, 5)} />{:else}
        <p class="t-detail muted">{m.nothing}</p>
      {/if}
    </section>
    <section class="leaders">
      <CardTitle title={m.people} small />
      <div class="cards">
        {#each largest as row (row.place.id)}
          {#if row.leader}
            <article>
              <a class="who" href="#/person/{row.leader.id}">
                <Portrait person={portrait(row.leader)} name={row.leader.name} silent />
                <span class="stack">
                  <strong class="t-row">{row.leader.name}</strong>
                  <span class="t-caption muted">{game.name(row.place)}</span>
                </span>
              </a>
              <span class="t-caption body">{people(row.people)} · {figure("gdpPerPerson", row.gdpPerPerson)}</span>
              <div class="push">
                <Button variant="soft" full href={address(row.place)}>{i18n.m.place.openCountry}</Button>
              </div>
            </article>
          {/if}
        {/each}
      </div>
    </section>
  </div>
</div>
{#if game.selected}<PlacePanel place={game.selected} width={380} />{:else}
  <Panel width={380} label={m.choose}><EmptyState icon="world" title={m.choose} text={m.chooseText} /></Panel>
{/if}

<style>
  .world {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .at {
    position: absolute;
  }

  .title {
    left: 20px;
    top: 18px;
    pointer-events: none;
  }

  .looks {
    right: 20px;
    top: 18px;
  }

  .legend {
    left: 20px;
    bottom: 76px;
    pointer-events: none;
  }

  .layers {
    left: 20px;
    right: 20px;
    bottom: 16px;
    pointer-events: none;
  }

  .layers > :global(*) {
    pointer-events: auto;
  }

  .desk {
    flex: none;
    height: 232px;
    padding: var(--space-14) var(--space-18);
    display: flex;
    gap: var(--space-26);
    border-top: 1px solid var(--line);
  }

  section {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .events {
    flex: 5 1 0;
  }

  .leaders {
    flex: 7 1 0;
  }

  .cards {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: var(--space-10);
  }

  article {
    min-width: 0;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
    padding: var(--space-14);
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    overflow: hidden;
  }

  article:nth-child(n + 4) {
    display: none;
  }

  .who {
    display: flex;
    align-items: center;
    gap: var(--space-10);
    text-decoration: none;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .push {
    margin-top: auto;
  }

  @media (max-width: 1700px) {
    article:nth-child(n + 3) {
      display: none;
    }
  }

  @media (max-height: 860px) {
    .legend {
      display: none;
    }

    .desk {
      height: 200px;
    }

    article > .t-caption {
      display: none;
    }
  }
</style>
