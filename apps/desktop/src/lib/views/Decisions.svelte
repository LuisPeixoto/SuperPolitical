<script lang="ts">
  import QuestCard from "../world/QuestCard.svelte";
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { DecisionInfo, DecisionsDetails } from "../engine/government.ts";
  import type { EventInfo } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import { actText, groupOf, metricText, verdict, verdictTone, type Group } from "../world/decisions.ts";
  import { axis } from "../world/economy.ts";
  import Figures from "../world/Figures.svelte";
  import { story } from "../world/news.ts";
  import { ago, date } from "../world/text.ts";

  /** Every decision of the player with what was expected and what happened (REL-05). */
  const m = $derived(i18n.m.decisions);
  const f = $derived(format());
  let data = $state.raw<DecisionsDetails | null>(null);
  let filter = $state<"all" | Group>("all");
  let chosen = $state<number | null>(null);
  let chain = $state.raw<EventInfo[]>([]);
  const followAll = follow<DecisionsDetails>((found) => (data = found));
  const followChain = follow<EventInfo[]>((found) => (chain = found));
  $effect(() => {
    void [game.month, power.changed];
    followAll("all", () => ask("decisions", {}));
  });
  const rows = $derived((data?.decisions ?? []).filter((one) => filter === "all" || groupOf(one.act) === filter));
  const one = $derived(data?.decisions.find((line) => line.number === chosen) ?? rows[0]);
  $effect(() => {
    const event = one?.event;
    if (event !== undefined) followChain(String(event), () => ask("event", { id: event }));
  });
  const measured = $derived(
    (data?.decisions ?? []).filter((line) => ["right", "mixed", "wrong"].includes(verdict(line))),
  );
  const right = $derived(measured.filter((line) => verdict(line) === "right").length);
</script>

{#if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data.decisions.length}
  <div class="alone"><EmptyState main title={m.none} text={m.noneText} icon="government" /></div>
{:else}
  <Board>
    <ScreenTitle title={m.title} sub={m.sub}>
      <Figures>
        <Figure label={m.count} value={f.number(data.decisions.length)} />
        <Figure
          label={m.right}
          value={measured.length ? f.percent((right * 100) / measured.length) : "—"}
          valueTone={right * 2 >= measured.length ? "positive" : "warning"}
        />
        <Figure
          label={m.waiting}
          value={f.number(data.decisions.filter((line) => verdict(line) === "waiting").length)}
        />
      </Figures>
      <Button href="#/month">{m.summary}</Button>
    </ScreenTitle>
    <QuestCard />
    <div class="pair">
      <Card>
        <CardTitle title={m.history}>
          <Chips
            label={m.history}
            options={(["all", "laws", "money", "people", "works"] as const).map((value) => ({
              value,
              label: m.filters[value],
            }))}
            value={filter}
            onchange={(value) => (filter = value)}
          />
        </CardTitle>
        <Table
          label={m.history}
          {rows}
          id={(row: DecisionInfo) => String(row.number)}
          height={430}
          onopen={(row: DecisionInfo) => (chosen = row.number)}
          columns={[
            {
              key: "date",
              label: m.date,
              width: 16,
              text: (row: DecisionInfo) => date(row.day),
              sort: (row: DecisionInfo) => row.day,
            },
            { key: "decision", label: m.decision, width: 33, text: (row: DecisionInfo) => actText(row.act) },
            {
              key: "expected",
              label: m.expected,
              width: 19,
              text: (row: DecisionInfo) => (row.expected ? metricText(row.metric, row.expected) : ""),
            },
            {
              key: "seen",
              label: m.seen,
              width: 19,
              text: (row: DecisionInfo) => (row.seen === null ? "" : metricText(row.metric, row.seen)),
            },
            {
              key: "result",
              label: m.result,
              width: 13,
              align: "right",
              text: (row: DecisionInfo) => fill(m.results[verdict(row)], { months: row.months }),
              tone: (row: DecisionInfo) => verdictTone[verdict(row)],
            },
          ]}
        />
      </Card>
      {#if one}
        <Card>
          <CardTitle title={actText(one.act)} note={date(one.day)} small />
          <KeyValues
            rows={[
              { label: m.expected, value: one.expected ? metricText(one.metric, one.expected) : "—" },
              {
                label: m.seen,
                value: one.seen === null ? "—" : metricText(one.metric, one.seen),
                tone: verdictTone[verdict(one)],
              },
            ]}
          />
          {#if chain.length}
            <Timeline
              label={m.after}
              direction="column"
              moments={[...chain]
                .reverse()
                .slice(-5)
                .map((event, at, all) => {
                  const { title, text, tone } = story(event, all[at - 1]);
                  return { when: ago(event.day), title, text, tone };
                })}
            />
          {/if}
        </Card>
      {/if}
    </div>
    {#if data.approval && data.approval.length > 1}
      {const marks = $derived(axis(data.approval))}
      <Card>
        <CardTitle title={m.popularity} note={m.popularityNote} />
        <LineChart
          label={m.popularity}
          series={[{ values: data.approval, tone: "you" }]}
          min={marks.min}
          max={marks.max}
          ticks={marks.ticks}
          labels={[data.months[0]!, data.months.at(-1)!].map((day) => f.monthShort(asDate(day)))}
          format={(value) => f.percent(value)}
          height={150}
        />
      </Card>
    {/if}
  </Board>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .pair {
    display: grid;
    grid-template-columns: minmax(0, 7fr) minmax(0, 4fr);
    gap: var(--gap-cards);
  }

  @media (max-width: 1500px) {
    .pair {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
