<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { OutbreakDetails } from "../engine/horizon.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import { axis, digits } from "./economy.ts";
  import { illness, told } from "./horizon.ts";
  import { date, people } from "./text.ts";

  /** A disease that travels, what is done about it, and medicine outside the state (SOC-07, SOC-14). */
  const m = $derived(i18n.m.horizon.outbreak);
  const f = $derived(format());
  let data = $state.raw<OutbreakDetails | null>(null);
  const followData = follow<OutbreakDetails>((found) => (data = found));
  $effect(() => {
    void [game.month, power.changed];
    const country = game.subject;
    followData(String(country), () => ask("outbreak", { country }));
  });
  const now = $derived(data?.outbreak?.open ? data.outbreak : null);
</script>

{#if data}
  {#if now}
    {const weeks = $derived(now.weeks.length > 1 ? now.weeks : [0, now.weeks[0] ?? 0])}
    {const marks = $derived(axis([0, ...weeks], 3))}
    <CardTitle title={told(illness(now.illness))} small note={m.weeks} />
    <LineChart
      label={m.weeks}
      series={[{ values: weeks, tone: "critical" }]}
      min={marks.min}
      max={marks.max}
      ticks={marks.ticks}
      labels={[f.monthShort(asDate(now.since)), i18n.m.time.today]}
      format={(value) => f.compact(value, digits(marks.ticks))}
      height={130}
    />
    <KeyValues
      height={36}
      rows={[
        {
          label: m.pace,
          value: fill(m.paceOf, { value: f.number(now.pace, 1) }),
          tone: now.pace > 1 ? "critical" : "positive",
        },
        { label: m.alert, value: fill(m.alertOf, { count: now.alert, all: now.regions }) },
        { label: m.had, value: people(now.had) },
        { label: m.dead, value: f.number(now.dead), tone: "critical" },
      ]}
    />
    {#if data.mine}
      <CardTitle title={m.respond} small />
      {#each horizon.rules?.progress.answers ?? [] as answer, which (answer.id)}
        {const done = $derived(now.answers[which] ?? null)}
        <ItemRow
          title={told(answer)}
          text={fill(m.answerText, { cost: f.money(data.costs[which] ?? 0, data.coin), cut: f.percent(answer.cut) })}
          tag={done === null ? undefined : fill(m.done, { date: date(done) })}
          tone="positive"
        >
          {#if done === null}
            <Button size="small" busy={horizon.busy} onclick={() => horizon.plan({ plan: "answer", which }, m.decided)}>
              {m.do}
            </Button>
          {/if}
        </ItemRow>
      {/each}
    {/if}
    <CardTitle title={m.worst} small />
    {#each now.worst as one (one.region.id)}
      <Meter
        small
        label={one.region.name}
        value={Math.min(100, one.ill * 4)}
        text={fill(m.ill, { value: f.number(one.ill, 1) })}
        tone="critical"
      />
    {/each}
  {:else if data.outbreak?.ended}
    <p class="t-detail muted">
      {told(illness(data.outbreak.illness))}: {fill(m.ended, { date: date(data.outbreak.ended) })}
    </p>
  {/if}
  <CardTitle title={m.care} small />
  <Meter small label={m.plans} value={data.plans} text={f.percent(data.plans)} tone="party-1" />
  <Meter small label={m.medicines} value={data.medicines} text={f.percent(data.medicines)} />
  <Meter small label={m.research} value={data.research} text={f.percent(data.research)} tone="warning" />
{/if}
