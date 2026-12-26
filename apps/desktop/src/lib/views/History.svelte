<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { ChangesDetails } from "../engine/affairs.ts";
  import { follow } from "../engine/follow.ts";
  import type { Answers, Day, EventInfo, PlaceId, Subject } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { blocName } from "../world/affairs.ts";
  import { valueOf } from "../world/economy.ts";
  import EventList from "../world/EventList.svelte";
  import { headlines, story } from "../world/news.ts";
  import { date, people, summary } from "../world/text.ts";

  /** What happened in this game, and the world on any day it has lived (REL-04). */
  const m = $derived(i18n.m.history);
  type Filter = Subject | "all";
  const filters: readonly Filter[] = ["all", ...headlines];
  let filter = $state<Filter>("all");
  let start = $state<Day>(0);
  let at = $state<Day | null>(null);
  let travelling = $state(false);
  let events = $state.raw<EventInfo[]>([]);
  let compared = $state.raw<Answers["compare"] | null>(null);
  let country = $state<number | null>(game.country);
  const today = $derived(game.day ?? 0);
  const viewing = $derived(at ?? game.past ?? today);
  const past = $derived(game.past !== null);
  const scope = $derived<Partial<PlaceId>>(country === null ? {} : { kind: "country", id: country });

  const followEvents = follow<EventInfo[]>((found) => (events = found));
  const followChanges = follow<Answers["compare"]>((found) => (compared = found));
  $effect(() => {
    void ask("series", { country: null }).then((series) => (start = series.months[0] ?? 0));
  });
  $effect(() => {
    void game.latest;
    const only: Subject[] = filter === "all" ? headlines : [filter];
    const asked = { ...scope, limit: 60, only };
    followEvents(JSON.stringify(asked), () => ask("events", asked));
  });
  $effect(() => {
    void game.month;
    const asked = { country, day: game.past };
    followChanges(JSON.stringify(asked), () => ask("compare", asked));
  });

  /** Regimes, borders and groups that are not what they were on the first day (MUN-06). */
  const changes = $derived(i18n.m.affairs.changes);
  let changed = $state.raw<ChangesDetails | null>(null);
  let sort = $state(0);
  const followMap = follow<ChangesDetails>((found) => (changed = found));
  $effect(() => {
    void game.month;
    followMap("changes", () => ask("changes", {}));
  });
  function changeOf(one: ChangesDetails["list"][number]): string {
    const place = game.name(one.place);
    if (one.kind === 0) return fill(changes.regime, { place, after: i18n.m.affairs.regimes[one.what]! });
    if (one.kind === 2) return fill(one.before ? changes.left : changes.joined, { place, bloc: blocName(one.what) });
    const region = one.region?.name ?? "";
    if (!one.by) return fill(changes.state, { region });
    return one.by.id === one.place.id
      ? fill(changes.back, { region })
      : fill(changes.border, { region, by: game.name(one.by) });
  }

  async function travel(day: Day | null) {
    travelling = true;
    try {
      await ask("past", { day });
      game.pulse = { ...game.pulse, past: day };
    } catch (error) {
      toasts.show((error as Error).message, { tone: "critical" });
    }
    at = null;
    travelling = false;
  }

  // One moment for each piece of the time lived, so the line never gets crowded: the newest event of each piece.
  const moments = $derived.by(() => {
    const PIECES = 7;
    const list = [...events].reverse();
    if (list.length === 0) return [];
    const [from, to] = [list[0]!.day, list.at(-1)!.day];
    const slots = new Map<number, EventInfo>();
    for (const event of list)
      slots.set(Math.min(PIECES - 1, Math.floor(((event.day - from) / Math.max(1, to - from)) * PIECES)), event);
    return [...slots.values()].map((event) => {
      const { title, tone } = story(event);
      return { when: format().monthShort(asDate(event.day)), title, tone };
    });
  });
  const ofPeople = ["people", "births", "deaths", "children", "old"] as const;
  const ofEconomy = ["inflation", "idle", "debt", "poverty", "life"] as const;
  type RowName = (typeof ofPeople)[number] | (typeof ofEconomy)[number];
  const rows = $derived(
    compared
      ? [...(compared.now.economy ? (["people", ...ofEconomy] as const) : ofPeople)].map((name) => ({
          name: name as RowName,
          then: compared!.then,
          now: compared!.now,
        }))
      : [],
  );
  const lived = (name: RowName): name is (typeof ofEconomy)[number] => ofEconomy.some((one) => one === name);
  const label = (name: RowName) =>
    lived(name)
      ? i18n.m.indicator.names[name]
      : name === "births"
        ? i18n.m.place.births
        : name === "deaths"
          ? i18n.m.place.deaths
          : i18n.m.summary[name];
  const value = (name: RowName, side: Answers["compare"]["now"]) =>
    lived(name)
      ? valueOf(name, side.economy?.[name] ?? 0, "USD")
      : name === "children" || name === "old"
        ? summary(name, (side[name] * 100) / Math.max(1, side.people))
        : people(side[name]);
</script>

<div class="page">
  <ScreenTitle title={m.title} sub={fill(m.sub, { from: date(start), to: date(today) })}>
    <Chips
      label={m.title}
      options={filters.map((one) => ({ value: one, label: i18n.m.news.filters[one] }))}
      value={filter}
      onchange={(one) => (filter = one)}
    />
    <Select
      label={m.country}
      options={[
        { value: "", label: m.world },
        ...(game.info?.countries ?? [])
          .map((one, id) => ({ value: String(id), label: game.name(one) }))
          .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
      ]}
      value={country === null ? "" : String(country)}
      onchange={(id) => (country = id === "" ? null : Number(id))}
    />
  </ScreenTitle>
  <Card>
    <CardTitle title={m.timeline} />
    {#if moments.length}<Timeline {moments} label={m.timeline} />{:else}
      <p class="t-detail muted">{i18n.m.world.nothing}</p>
    {/if}
  </Card>
  {#if changed}
    <Card>
      <CardTitle
        title={changes.title}
        note={changed.juntas.length ? format().plural(changes.juntas, changed.juntas.length) : undefined}
      >
        <Chips
          label={changes.title}
          options={changes.filters.map((label, at) => ({ value: String(at), label }))}
          value={String(sort)}
          onchange={(one) => (sort = Number(one))}
        />
      </CardTitle>
      {const list = $derived(changed.list.filter((one) => one.kind === sort).slice(0, 7))}
      {#if list.length}
        <Timeline
          label={changes.title}
          moments={[...list].reverse().map((one) => ({
            when: format().monthShort(asDate(one.day)),
            title: changeOf(one),
            tone: one.kind === 0 ? (one.what === 2 ? "critical" : "positive") : one.kind === 1 ? "warning" : "party-1",
          }))}
        />
      {:else}<p class="t-detail muted">{changes.none}</p>{/if}
    </Card>
  {/if}
  <div class="grid">
    <Card>
      <CardTitle title={i18n.m.world.events} note={format().number(events.length)} />
      <div class="events"><EventList {events} /></div>
    </Card>
    <Card>
      <CardTitle title={fill(m.then, { date: date(viewing) })} />
      <div class="map">
        <WorldMap still label={fill(m.then, { date: date(viewing) })} layer="demographics" {past} />
      </div>
      {#if past && compared}<p class="t-base">{format().plural(m.leaders, compared.newLeaders)}</p>{/if}
      {#if compared}
        <div class="changes">
          <Table
            label={m.since}
            columns={[
              { key: "name", label: m.since, width: 50, text: (row) => label(row.name) },
              {
                key: "then",
                label: format().monthShort(asDate(compared.then.day)),
                width: 25,
                align: "right",
                text: (row) => value(row.name, row.then),
              },
              {
                key: "now",
                label: format().monthShort(asDate(compared.now.day)),
                width: 25,
                align: "right",
                text: (row) => value(row.name, row.now),
              },
            ]}
            {rows}
            id={(row) => row.name}
          />
        </div>
      {/if}
    </Card>
  </div>
  <footer>
    <span class="t-base muted">{date(start)}</span>
    <input
      type="range"
      aria-label={m.slider}
      aria-valuetext={date(viewing)}
      min={start}
      max={today}
      value={viewing}
      disabled={travelling || today === start}
      oninput={(event) => (at = Number(event.currentTarget.value))}
      onchange={(event) => {
        const day = Number(event.currentTarget.value);
        void travel(day >= today ? null : day);
      }}
    />
    <span class="t-base muted">{date(today)}</span>
    <strong class="t-card-title-small" aria-live="polite">
      {fill(travelling ? m.travelling : m.viewing, { date: date(viewing) })}
    </strong>
    <Button variant="primary" disabled={!past} busy={travelling} onclick={() => travel(null)}>{m.today}</Button>
  </footer>
</div>

<style>
  .page {
    flex: 1;
    min-width: 0;
    padding: var(--page-padding);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
  }

  .grid {
    flex: 1;
    min-height: 420px;
    display: grid;
    grid-template-columns: minmax(0, 6fr) minmax(0, 5fr);
    gap: var(--gap-cards);
  }

  .grid > :global(*) {
    min-height: 0;
  }

  .events {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .changes {
    flex: none;
  }

  .map {
    position: relative;
    flex: 1;
    min-height: 180px;
    border-radius: var(--radius-tile);
    overflow: hidden;
  }

  footer {
    display: flex;
    align-items: center;
    gap: var(--space-14);
  }

  input {
    flex: 1;
    min-width: 0;
    accent-color: var(--you);
  }
</style>
