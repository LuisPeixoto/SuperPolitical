<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { Answers, EventInfo, MonthlySeries, PlaceId } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Mark } from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Panel from "../ui/Panel.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import type { Tone } from "../ui/types.ts";
  import EventList from "../world/EventList.svelte";
  import Heading from "../world/Heading.svelte";
  import { point, story } from "../world/news.ts";
  import { address, date, people } from "../world/text.ts";

  /** The world by itself: nobody plays, and everything can be watched (MOD-01). */
  const m = $derived(i18n.m.observer);
  const shell = $derived(i18n.m.shell);
  let events = $state.raw<EventInfo[]>([]);
  let series = $state.raw<MonthlySeries | null>(null);
  let health = $state.raw<(Answers["check"] & { day: number }) | null>(null);
  let checking = $state(false);
  let followed = $state<PlaceId | null>(null);

  const followEvents = follow<EventInfo[]>((found) => (events = found));
  const followSeries = follow<Answers["series"]>((found) => (series = found));
  $effect(() => {
    void game.latest;
    if (!game.open) return;
    followEvents("events", () => ask("events", { limit: 24, only: ["elections", "offices", "deaths", "parliaments"] }));
  });
  $effect(() => {
    void game.month;
    if (!game.open) return;
    followSeries("series", () => ask("series", { country: null }));
  });
  async function check() {
    checking = true;
    try {
      health = { ...(await ask("check", {})), day: game.day ?? 0 };
    } finally {
      checking = false;
    }
  }

  const marks = $derived<Mark[]>(
    events.slice(0, 5).flatMap((event) => {
      const at = point(event);
      const { title, icon, tone } = story(event);
      const onopen = () => (location.hash = `/news/${event.id}`);
      return at ? [{ key: event.id, longitude: at[0], latitude: at[1], icon, tone, label: title, onopen }] : [];
    }),
  );
  const life = $derived(series && game.day !== undefined ? game.day - series.months[0]! + 1 : 1);
  const thin = (values: number[]) => {
    const every = Math.max(1, Math.floor(values.length / 120));
    return values.filter((_, i) => i % every === 0 || i === values.length - 1);
  };
  const share = (part: number[]) => part.map((value, i) => (value * 100) / Math.max(1, series!.people[i]!));
  // Months are not all as long: each one is counted by its days.
  const yearly = (counts: number[]) =>
    counts.slice(1).map((count, i) => ((count - counts[i]!) * 365.25) / (series!.months[i + 1]! - series!.months[i]!));
  const charts = $derived.by(() => {
    if (!series || series.months.length < 3) return [];
    const s = i18n.m.summary;
    const make = (label: string, values: number[], tone: Tone, text: (value: number) => string) => {
      const kept = thin(values);
      const [low, high] = [Math.min(...kept), Math.max(...kept)];
      const room = (high - low || Math.abs(high) || 1) * 0.15;
      return { label, values: kept, tone, text, min: low - room, max: high + room, last: text(values.at(-1)!) };
    };
    const percent = (value: number) => format().percent(value, 1);
    return [
      make(s.people, series.people, "positive", people),
      make(s.births, yearly(series.births), "party-1", people),
      make(s.deaths, yearly(series.deaths), "critical", people),
      make(s.old, share(series.old), "warning", percent),
    ];
  });
  const marksOfTime = $derived(
    series ? [series.months[0]!, series.months.at(-1)!].map((day) => format().monthShort(asDate(day))) : [],
  );
</script>

<main class="page">
  <Heading title={m.title} sub={m.sub}>
    <span class="day">
      <strong class="t-card-title numbers">{date(game.day ?? 0)}</strong>
      <span class="t-base muted numbers">{fill(m.day, { day: format().number(life) })}</span>
    </span>
    <Segmented
      label={shell.speed}
      options={[
        { value: "0", text: "II", label: shell.pause },
        { value: "1", text: "1×", label: shell.normal },
        { value: "5", text: "5×", label: shell.fast },
        { value: "20", text: "20×", label: i18n.m.time.veryFast },
        { value: "200", text: "200×", label: shell.fastest },
      ]}
      value={String(game.speedNow)}
      onchange={(speed) => void game.speed(Number(speed))}
    />
    <Button href="#/world">{m.screens}</Button>
  </Heading>
  <div class="stage">
    <WorldMap
      label={i18n.m.world.map}
      {marks}
      selected={followed}
      onpick={(place) => {
        followed = place;
        game.selected = place;
      }}
    />
    <div class="now">
      <Panel kind="float" width={390}>
        <CardTitle title={m.now} main />
        {#if events.length}<EventList events={events.slice(0, 6)} short />{:else}
          <p class="t-detail muted">{i18n.m.world.nothing}</p>
        {/if}
      </Panel>
    </div>
    <div class="health">
      <Panel kind="float" width={360}>
        <CardTitle title={m.healthy} />
        <KeyValues
          rows={[
            {
              label: m.closed,
              value: health ? (health.faults.length ? m.no : m.yes) : m.never,
              tone: health ? (health.faults.length ? "critical" : "positive") : "muted",
            },
            {
              label: m.faults,
              value: health ? (health.faults.length ? String(health.faults.length) : m.none) : m.never,
              tone: health?.faults.length ? "critical" : "positive",
            },
            { label: m.events, value: health ? format().number(health.events) : m.never },
            { label: m.checked, value: health ? date(health.day) : m.never },
            { label: m.cost, value: fill(m.ms, { value: format().number((game.pulse.cost ?? 0) / 1000, 1) }) },
          ]}
        />
        <div class="answers">
          <Button full busy={checking} onclick={check}>{m.check}</Button>
          <Button full href={followed ? address(followed) : "#/search"}>
            {followed ? i18n.m.place.onMap : m.follow}
          </Button>
        </div>
      </Panel>
    </div>
    {#if charts.length}
      <div class="charts">
        <Panel kind="float">
          <ul>
            {#each charts as chart (chart.label)}
              <li>
                <div class="row">
                  <strong class="t-row">{chart.label}</strong><strong class="t-row numbers">{chart.last}</strong>
                </div>
                <LineChart
                  label={chart.label}
                  series={[{ values: chart.values, tone: chart.tone }]}
                  min={chart.min}
                  max={chart.max}
                  ticks={[]}
                  labels={marksOfTime}
                  height={96}
                />
              </li>
            {/each}
          </ul>
        </Panel>
      </div>
    {/if}
  </div>
</main>

<style>
  .page {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .day {
    display: flex;
    flex-direction: column;
    text-align: right;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .now,
  .health,
  .charts {
    position: absolute;
  }

  .now {
    left: 28px;
    top: 24px;
  }

  .health {
    right: 28px;
    top: 24px;
  }

  .charts {
    left: 28px;
    right: 28px;
    bottom: 24px;
  }

  ul {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-26);
  }

  .answers {
    display: grid;
    gap: var(--space-8);
  }

  .row {
    display: flex;
    justify-content: space-between;
    gap: var(--space-8);
  }

  @media (max-height: 860px) {
    .charts {
      display: none;
    }
  }
</style>
