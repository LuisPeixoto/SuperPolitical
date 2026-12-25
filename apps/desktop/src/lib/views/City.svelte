<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { Answers, EventInfo, PlaceDetails, PlaceId } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import CardTitle from "../ui/CardTitle.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import Table from "../ui/Table.svelte";
  import Bars from "../world/Bars.svelte";
  import Calendar from "../world/Calendar.svelte";
  import Life from "../world/Life.svelte";
  import EventList from "../world/EventList.svelte";
  import FigureGrid from "../world/FigureGrid.svelte";
  import LeaderCard from "../world/LeaderCard.svelte";
  import { kindOf, people } from "../world/text.ts";

  /** One municipality, as close as the data goes: its places, who governs it, its figures and what happened there (DAD-07). */
  let { town }: { town: number } = $props();
  const m = $derived(i18n.m.place);
  let details = $state.raw<PlaceDetails | null>(null);
  let happened = $state.raw<{ at: number; events: EventInfo[] } | null>(null);

  const followTown = follow<Answers["place"]>((found) => {
    details = found;
    game.country = found.country.id;
  });
  const followEvents = follow<{ at: number; events: EventInfo[] }>((found) => (happened = found));
  $effect(() => {
    void [game.month, game.latest];
    const id = town;
    game.town = id;
    followTown(`${id}`, () => ask("place", { kind: "town", id }));
    followEvents(`${id}`, async () => ({ at: id, events: await ask("events", { kind: "town", id, limit: 30 }) }));
  });

  /** Nothing while the ones of this city have not arrived: the ones of another city would be a lie. */
  const events = $derived(happened?.at === town ? happened.events : null);
  const shown = $derived(details?.place.id === town ? details : null);
  const places = $derived(shown?.places?.largest ?? []);
  function pick(place: PlaceId) {
    if (place.kind === "town") location.hash = `/city/${place.id}`;
  }
</script>

<div class="stage">
  <WorldMap label={i18n.m.world.map} focus={{ kind: "town", id: town }} onpick={pick} />
  {#if shown}
    <div class="at">
      <Panel kind="float">
        <span class="t-caption muted">
          <a href="#/world">{i18n.m.world.title}</a> /
          <a href="#/country/{shown.country.id}">{game.name(shown.country)}</a>
          /
          <a href="#/region/{shown.region?.id}">{shown.region?.name}</a>
        </span>
        <h1 class="t-title-side">{shown.place.name}</h1>
        <span class="t-caption muted">{kindOf(shown.place, shown.country.id)}</span>
      </Panel>
    </div>
  {/if}
</div>
<aside>
  {#if !shown}<Loading lines={10} />{:else}
    <section>
      <CardTitle title={m.peopleOf} />
      <div class="leaders">
        <LeaderCard leader={shown.leader} title={m.leader.town} />
        {#if shown.above?.[0]}<LeaderCard leader={shown.above[0]} title={m.leader.region} />{/if}
        {#if shown.above?.[1]}<LeaderCard leader={shown.above[1]} title={m.leader.country} />{/if}
      </div>
    </section>
    <section>
      <CardTitle
        title={m.places}
        note={fill(m.placesCount, { shown: places.length, count: format().number(shown.places?.count ?? 0) })}
      />
      <Table
        label={m.places}
        columns={[
          { key: "name", label: m.place, width: 70, text: (row) => row[0], sort: (row) => row[0] },
          {
            key: "people",
            label: m.people,
            width: 30,
            align: "right",
            text: (row) => people(row[1]),
            sort: (row) => row[1],
          },
        ]}
        rows={places}
        id={(row) => `${row[0]} ${row[2]} ${row[3]}`}
        height={Math.min(220, 40 + places.length * 34)}
      />
    </section>
    <section>
      <CardTitle title={m.tabs.economy} />
      <FigureGrid
        details={shown}
        names={["gdp", "gdpPerPerson", "revenue", "spending", "debt", "incomePerPerson", "unemployment", "companies"]}
      />
    </section>
    <section>
      <CardTitle title={m.lives} />
      <Bars
        tone="party-1"
        rows={shown.makes
          .map((value, at) => ({ label: i18n.m.lists.sectors[at]!, value, text: format().percent(value) }))
          .sort((a, b) => b.value - a.value)
          .slice(0, 5)}
      />
    </section>
    <section>
      <CardTitle title={i18n.m.nav.population} />
      <div class="crowd">
        <div>
          {#each shown.people.ages as count, at (at)}
            <Meter
              small
              label={m.agesAre[at]!}
              value={(count * 100) / Math.max(1, shown.people.total)}
              text={people(count)}
              tone="party-1"
            />
          {/each}
        </div>
        <div>
          {#each shown.people.incomes as count, at (at)}
            <Meter
              small
              label={fill(m.incomeOf, { level: m.incomesAre[at]!.toLocaleLowerCase() })}
              value={(count * 100) / Math.max(1, shown.people.total)}
              text={people(count)}
              tone={(["critical", "warning", "positive"] as const)[at]}
            />
          {/each}
          <Meter
            small
            label={m.working}
            value={shown.people.working ?? 0}
            text={format().percent(shown.people.working ?? 0)}
          />
          <Meter
            small
            label={m.schooled}
            value={shown.people.schooled ?? 0}
            text={format().percent(shown.people.schooled ?? 0)}
          />
        </div>
      </div>
    </section>
    <section>
      <CardTitle title={m.services} />
      <FigureGrid
        details={shown}
        names={[
          "development",
          "schoolPlaces",
          "hospitalBeds",
          "bedsPerTenThousand",
          "homicides",
          "homicidesPerHundredThousand",
        ]}
      />
      <Life details={shown} />
      <KeyValues
        rows={[
          { label: m.figures.population, value: people(shown.people.total) },
          ...(shown.code && /^\d+$/.test(shown.code) ? [{ label: m.code, value: shown.code }] : []),
        ]}
      />
      <p class="t-caption muted">{m.atStart}</p>
    </section>
    <section>
      <CardTitle title={m.nextVote} />
      <Calendar calendar={shown.calendar} />
    </section>
    <section>
      <CardTitle title={m.happened} />
      {#if events?.length}<EventList {events} />{:else if events}<p class="t-detail muted">{m.noEvents}</p>{/if}
    </section>
  {/if}
</aside>

<style>
  .stage {
    position: relative;
    flex: 1;
    min-width: 0;
  }

  .at {
    position: absolute;
    left: 20px;
    top: 18px;
    max-width: calc(100% - 40px);
  }

  aside {
    position: relative;
    width: 640px;
    max-width: 50%;
    flex: none;
    border-left: 1px solid var(--line);
    padding: var(--space-16) var(--space-20);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-20);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .crowd {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: var(--space-20);
  }

  .crowd > div {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .leaders {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: var(--space-14);
  }
</style>
