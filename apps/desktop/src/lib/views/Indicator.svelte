<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import { indicatorNames, type EventInfo, type IndicatorDetails, type IndicatorName } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import CauseChain from "../ui/CauseChain.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import type { Tone } from "../ui/types.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { axis, digits, upCloseValue } from "../world/economy.ts";
  import EventList from "../world/EventList.svelte";
  import { story } from "../world/news.ts";
  import { date } from "../world/text.ts";

  /** Any number of a country opened up: how it moved, what it is made of, where it came from and why (INT-05, DAD-06). */
  let { name }: { name: IndicatorName } = $props();
  const m = $derived(i18n.m.indicator);
  const lists = $derived(i18n.m.lists);
  let data = $state.raw<{ key: string; answer: IndicatorDetails } | null>(null);
  let empty = $state<string | null>(null);
  const key = $derived(`${name} ${game.subject}`);
  const followIndicator = follow<{ key: string; answer: IndicatorDetails }>(
    (found) => ([data, empty] = [found, null]),
    () => (empty = key),
  );
  $effect(() => {
    void game.month;
    const [asked, of, country] = [key, name, game.subject];
    followIndicator(asked, async () => ({ key: asked, answer: await ask("indicator", { name: of, country }) }));
  });
  const main: IndicatorName[] = ["inflation", "product", "idle", "debt", "approval"];
  const f = $derived(format());

  /** The names of the parts: `basket0`, `sector3` and `group1` are positions in the lists, and the others are words. */
  function part(id: string): string {
    const [, list, at] = /^([a-z]+)(\d+)$/i.exec(id) ?? [];
    const named: Record<string, readonly string[]> = {
      basket: lists.basket,
      sector: lists.sectors,
      product: lists.products,
      group: lists.groups,
      cause: lists.causes,
      service: lists.services,
      age: i18n.m.place.agesAre,
    };
    return (list && named[list]?.[Number(at)]) || (m.keys[id as keyof typeof m.keys] ?? id);
  }
  const shade = (value: number, hurts: boolean): Tone =>
    value < 0 ? (hurts ? "positive" : "critical") : hurts ? "warning" : "positive";
  /** The line of the world has fewer points, spread over the same time. */
  const middle = (answer: IndicatorDetails) => answer.world.map(([, value]) => value);
  const chain = (events: EventInfo[]) =>
    [...events]
      .reverse()
      .slice(-5)
      .map((event, at, all) => {
        const { title, icon, tone } = story(event, all[at - 1]);
        return { icon, tone, text: title };
      });
  const partsNote = $derived(m.partsAre[name as keyof typeof m.partsAre] ?? m.partsAre.other);
</script>

{#if empty === key}
  <div class="alone">
    <EmptyState main title={i18n.m.nav.noEconomy} text={i18n.m.nav.noEconomyText} icon="world">
      <CountryPicker />
    </EmptyState>
  </div>
{:else if data?.key !== key}
  <div class="alone"><Loading lines={8} /></div>
{:else}
  {const one = $derived(data.answer)}
  {const seen = $derived(one.line.length > 1)}
  {const marks = $derived(
    axis([
      ...one.line,
      ...(name === "people" || name === "product" ? [] : middle(one)),
      ...(one.target === null ? [] : [one.target]),
    ]),
  )}
  {const compared = $derived(
    name !== "people" && name !== "product" && name !== "dollar" && name !== "income" && name !== "each",
  )}
  {const value = (number: number) => upCloseValue(name, number, one.money.code)}
  <Board>
    <ScreenTitle title={fill(m.title, { name: m.names[name], value: value(one.value) })} sub={m.sub}>
      <Chips
        label={m.choose}
        options={main.map((id) => ({ value: id, label: m.names[id] }))}
        value={name}
        onchange={(id) => (location.hash = `/indicator/${id}`)}
      />
      <Select
        label={m.choose}
        hideLabel
        options={indicatorNames.map((id) => ({ value: id, label: m.names[id] }))}
        value={name}
        onchange={(id) => (location.hash = `/indicator/${id}`)}
      />
      <CountryPicker />
    </ScreenTitle>
    <div class="top">
      <Card>
        <CardTitle title={m.line}>
          <Legend
            items={[
              { label: game.name(one.place), tone: "you" },
              ...(compared ? [{ label: m.middle, tone: "party-1" as Tone }] : []),
              ...(one.target === null ? [] : [{ label: m.target, tone: "positive" as Tone }]),
            ]}
          />
        </CardTitle>
        <LineChart
          label={m.line}
          series={[
            { values: seen ? one.line : [one.value, one.value], tone: "you" },
            ...(compared ? [{ values: seen ? middle(one) : [one.middle, one.middle], tone: "party-1" as Tone }] : []),
            ...(one.target === null ? [] : [{ values: [one.target, one.target], tone: "positive" as Tone }]),
          ]}
          min={marks.min}
          max={marks.max}
          ticks={marks.ticks}
          labels={seen
            ? [one.months[0]!, one.months.at(-1)!].map((day) => f.monthShort(asDate(day)))
            : [i18n.m.time.today]}
          format={(number) =>
            Math.abs(marks.max) >= 10_000 ? f.compact(number) : f.number(number, digits(marks.ticks))}
          height={300}
        />
      </Card>
      <Card>
        <CardTitle title={m.from} />
        <p class="t-base body">{m.how[name]}</p>
        <KeyValues
          rows={[
            { label: m.origin, value: m.live, tone: "positive" },
            { label: m.period, value: `${date(one.since)} – ${date(one.months.at(-1)!)}` },
            { label: m.started, value: one.origin.period || "—" },
            {
              label: m.confidence,
              value: i18n.m.ui.origin[one.origin.confidence],
              tone: one.origin.confidence === "official" ? "positive" : "warning",
            },
            { label: m.closed, value: m.yes, tone: "positive" },
          ]}
        />
        {#if one.origin.source}<p class="t-caption muted selectable" lang="en">{one.origin.source}</p>{/if}
      </Card>
    </div>
    <div class="three">
      <Card>
        <CardTitle title={m.parts} note={one.parts.length ? partsNote : undefined} />
        {#if one.parts.length}
          <Bars
            rows={one.parts.map((row) => ({
              label: part(row.key),
              value: row.value,
              text: name === "inflation" || row.value < 0 ? f.signed(row.value) : f.number(row.value, 1),
              tone: shade(row.value, one.hurts),
            }))}
          />
        {:else}<p class="t-detail muted">{m.none}</p>{/if}
      </Card>
      <Card>
        <CardTitle title={m.why} />
        {#if one.why?.length}
          <CauseChain label={m.why} causes={chain(one.why)} />
          <EventList events={one.why.slice(0, 4)} short />
        {:else}<p class="t-detail muted">{m.noWhy}</p>{/if}
      </Card>
      <Card>
        <CardTitle title={m.where} />
        {#if one.regions.length > 1}
          <Table
            label={m.where}
            rows={one.regions}
            id={(row: IndicatorDetails["regions"][number]) => String(row.place.id)}
            height={280}
            onopen={(row: IndicatorDetails["regions"][number]) => (location.hash = `/region/${row.place.id}`)}
            columns={[
              {
                key: "name",
                label: i18n.m.place.name,
                width: 62,
                text: (row: IndicatorDetails["regions"][number]) => row.place.name,
                sort: (row: IndicatorDetails["regions"][number]) => row.place.name,
              },
              {
                key: "value",
                label: m.names[name],
                width: 38,
                align: "right",
                text: (row: IndicatorDetails["regions"][number]) => value(row.value),
                sort: (row: IndicatorDetails["regions"][number]) => row.value,
              },
            ]}
          />
        {:else}<p class="t-detail muted">{m.whole}</p>{/if}
      </Card>
    </div>
  </Board>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .top {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(0, 1fr);
    gap: var(--gap-cards);
  }

  .three {
    flex: 1;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }
</style>
