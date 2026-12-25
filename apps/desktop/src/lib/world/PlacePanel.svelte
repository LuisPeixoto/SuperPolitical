<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { Answers, EventInfo, FigureName, PlaceDetails, PlaceId } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import Tag from "../ui/Tag.svelte";
  import Calendar from "./Calendar.svelte";
  import EventList from "./EventList.svelte";
  import FigureGrid from "./FigureGrid.svelte";
  import Life from "./Life.svelte";
  import LeaderCard from "./LeaderCard.svelte";
  import { address, figure, inside, kindOf, people } from "./text.ts";

  /** Everything about a place, beside the map (MAP-02). It follows the time while it passes. */
  let { place, width = 420, open = true }: { place: PlaceId; width?: number; open?: boolean } = $props();
  type Tab = "general" | "economy" | "services" | "people" | "elections" | "history";
  const tabs: readonly Tab[] = ["general", "economy", "services", "people", "elections", "history"];
  const m = $derived(i18n.m.place);
  let tab = $state<Tab>("general");
  let details = $state.raw<PlaceDetails | null>(null);
  let happened = $state.raw<{ at: string; events: EventInfo[] } | null>(null);

  // The numbers are ready at once and the events come from the disk, so the panel does not wait for both.
  const followPlace = follow<Answers["place"]>((found) => (details = found));
  const followEvents = follow<{ at: string; events: EventInfo[] }>((found) => (happened = found));
  $effect(() => {
    const { kind, id } = place;
    void [game.month, game.latest];
    followPlace(`${kind} ${id}`, () => ask("place", { kind, id }));
    const at = `${kind} ${id}`;
    followEvents(at, async () => ({ at, events: await ask("events", { kind, id, limit: 40 }) }));
  });

  /** Nothing while the ones of this place have not arrived: the ones of another place would be a lie. */
  const events = $derived(happened?.at === `${place.kind} ${place.id}` ? happened.events : null);
  const shown = $derived(details?.place.kind === place.kind && details.place.id === place.id ? details : null);
  const word = $derived(shown ? kindOf(shown.place, shown.country.id) : "");
  const under = $derived.by(() => {
    if (!shown) return "";
    if (shown.place.kind === "country") {
      const continent = m.continents[shown.continent as keyof typeof m.continents] ?? "";
      return inside(m.standing[shown.standing ?? 0]!, continent);
    }
    const parent = shown.region ? `${shown.region.name}, ${game.name(shown.country)}` : game.name(shown.country);
    return inside(word, parent);
  });
  const general = $derived<FigureName[]>(
    place.kind === "country"
      ? ["area", "gdp", "gdpPerPerson", "unemployment", "development", "density"]
      : ["area", "gdp", "gdpPerPerson", "revenue", "spending", "debt", "unemployment", "development"],
  );
  const economy: FigureName[] = [
    "gdp",
    "gdpPerPerson",
    "income",
    "incomePerPerson",
    "revenue",
    "spending",
    "debt",
    "debtOfRevenue",
    "labourForce",
    "unemployed",
    "unemployment",
    "companies",
  ];
  const services: FigureName[] = [
    "development",
    "schoolPlaces",
    "hospitalBeds",
    "bedsPerTenThousand",
    "homicides",
    "homicidesPerHundredThousand",
  ];
  const share = (count: number) => (shown && shown.people.total ? (count * 100) / shown.people.total : 0);
</script>

<Panel {width} label={shown ? game.name(shown.place) : m.tabs.general}>
  {#if !shown}
    <Loading lines={8} />
  {:else}
    <header>
      <div class="row">
        <h2 class="t-title-side">{game.name(shown.place)}</h2>
        {#if shown.place.code}<Tag text={shown.place.code} />{/if}
      </div>
      <p class="t-base muted">{under}</p>
    </header>
    <div class="tabs" role="tablist">
      {#each tabs as one (one)}
        <button type="button" role="tab" class="t-base" aria-selected={tab === one} onclick={() => (tab = one)}>
          {m.tabs[one]}
        </button>
      {/each}
    </div>
    <div class="content" role="tabpanel" aria-label={m.tabs[tab]}>
      {#if tab === "general"}
        <LeaderCard leader={shown.leader} title={m.leader[place.kind]} large />
        <KeyValues
          rows={[
            { label: m.figures.population, value: people(shown.people.total) },
            ...(shown.capital ? [{ label: m.capital, value: shown.capital }] : []),
            ...(shown.divisions?.regions
              ? [
                  {
                    label: m.divisions,
                    value: `${people(shown.divisions.regions)} × ${game.info?.countries[shown.country.id]?.regionWord ?? ""}`,
                  },
                ]
              : []),
            ...(shown.divisions
              ? [
                  {
                    label: shown.divisions.regions ? "" : m.divisions,
                    value: `${people(shown.divisions.towns)} × ${game.info?.countries[shown.country.id]?.townWord ?? ""}`,
                  },
                ]
              : []),
          ]}
        />
        <FigureGrid details={shown} names={general} />
        <p class="t-caption muted">{m.atStart}</p>
      {:else if tab === "economy" || tab === "services"}
        <FigureGrid details={shown} names={tab === "economy" ? economy : services} />
        {#if tab === "services"}<Life details={shown} />{/if}
        <p class="t-caption muted">{m.atStart}</p>
      {:else if tab === "people"}
        <strong class="t-row">{m.ages}</strong>
        {#each shown.people.ages as count, at (at)}
          <Meter small label={m.agesAre[at]!} value={share(count)} text={people(count)} tone="party-1" />
        {/each}
        <strong class="t-row">{m.incomes}</strong>
        {#each shown.people.incomes as count, at (at)}
          <Meter small label={m.incomesAre[at]!} value={share(count)} text={people(count)} />
        {/each}
        <KeyValues
          rows={[
            { label: m.schooled, value: figure("debtOfRevenue", shown.people.schooled) },
            { label: m.working, value: figure("debtOfRevenue", shown.people.working) },
            ...(shown.changes
              ? [
                  { label: m.births, value: people(shown.changes.births) },
                  { label: m.deaths, value: people(shown.changes.deaths) },
                ]
              : []),
          ]}
        />
      {:else if tab === "elections"}
        <Calendar calendar={shown.calendar} />
        <p class="t-caption muted">{m.noResults}</p>
      {:else if !events}
        <Loading lines={4} />
      {:else if events.length}
        <EventList {events} short />
      {:else}
        <p class="t-detail muted">{m.noEvents}</p>
      {/if}
    </div>
    {#if open}
      <div class="actions">
        {#if place.kind === "town"}
          <Button variant="primary" full href={address(place)}>{m.openCity}</Button>
        {:else}
          <Button variant="primary" full href={address(shown.country)}>
            {place.kind === "country" ? m.openCountry : game.name(shown.country)}
          </Button>
        {/if}
        {#if shown.leader}<Button full href="#/person/{shown.leader.person.id}">{m.dossier}</Button>{/if}
      </div>
    {/if}
  {/if}
</Panel>

<style>
  header {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-10);
  }

  h2 {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .tabs {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    column-gap: var(--space-16);
    border-bottom: 1px solid var(--line);
  }

  .tabs button {
    border: 0;
    border-bottom: 3px solid transparent;
    background: none;
    color: var(--muted);
    padding: var(--space-6) 0;
  }

  .tabs button[aria-selected="true"] {
    color: var(--ink);
    font-weight: 600;
    border-bottom-color: var(--you);
  }

  .content {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  .content > :global(*) {
    flex: none;
  }

  .actions {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--space-8);
  }
</style>
