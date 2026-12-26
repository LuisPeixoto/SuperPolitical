<script lang="ts">
  import { backend } from "../backend.ts";
  import LineChart from "../charts/LineChart.svelte";
  import Scatter from "../charts/Scatter.svelte";
  import Sparkline from "../charts/Sparkline.svelte";
  import { ask } from "../engine/client.ts";
  import { reportNames, type ReportDetails, type ReportName } from "../engine/elections.ts";
  import { follow } from "../engine/follow.ts";
  import type { IndicatorName } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { axis, changeTone, digits, upCloseValue } from "../world/economy.ts";
  import { date } from "../world/text.ts";

  /** A country against others, against the world and against itself, in eleven reports (REL-01, REL-03, REL-07). */
  const m = $derived(i18n.m.votes.reports);
  const f = $derived(format());
  const icons: Record<ReportName, string> = {
    economic: "economy",
    fiscal: "government",
    political: "politics",
    electoral: "elections",
    demographic: "demographics",
    social: "society",
    military: "defense",
    diplomatic: "diplomacy",
    business: "business",
    environmental: "environment",
    infrastructure: "infrastructure",
  };
  const colors: Tone[] = ["you", "positive", "party-1", "party-2"];
  let kind = $state<ReportName>("economic");
  let span = $state("0");
  let others = $state<number[]>([]);
  let data = $state.raw<ReportDetails | null>(null);
  const followReport = follow<ReportDetails>((found) => (data = found));
  $effect(() => {
    void game.month;
    const question = { kind, country: game.subject, others: [...others], months: Number(span) };
    followReport(JSON.stringify(question), () => ask("report", question));
  });
  const named = (name: IndicatorName) => i18n.m.indicator.names[name];
  const countries = $derived(
    (game.info?.countries ?? [])
      .map((one, id) => ({ value: String(id), label: game.name(one) }))
      .filter((one) => Number(one.value) !== game.subject && !others.includes(Number(one.value)))
      .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
  );
  const strength = (value: number) =>
    fill(Math.abs(value) > 0.6 ? m.strong : Math.abs(value) > 0.3 ? m.some : m.weak, { value: f.number(value, 2) });
  const moved = (by: number) => (by > 0 ? fill(m.up, { count: by }) : by < 0 ? fill(m.down, { count: -by }) : m.same);
  /** The numbers in columns, for a spreadsheet. */
  async function copy(report: ReportDetails) {
    const rows = [
      report.lines.map((line) => game.name(line.place)).join("\t"),
      ...(report.lines[0]?.values ?? []).map((_, at) =>
        report.lines.map((line) => line.values[at]?.toFixed(3) ?? "").join("\t"),
      ),
    ];
    await navigator.clipboard.writeText(rows.join("\n")).then(() => toasts.show(m.copied, { tone: "positive" }));
  }
</script>

<Panel edge="right" width={280} label={m.title}>
  <CardTitle title={m.title} />
  <div class="list" role="radiogroup" aria-label={m.title}>
    {#each reportNames as name (name)}
      <button type="button" role="radio" class="t-row" aria-checked={kind === name} onclick={() => (kind = name)}>
        <Icon name={icons[name]} size={20} current={kind === name} />{m.names[name]}
      </button>
    {/each}
  </div>
  {#if data}
    <div class="push">
      <Button full onclick={() => void backend.print().catch(() => toasts.show(m.noPrint, { tone: "critical" }))}>
        {m.pdf}
      </Button>
      <Button full onclick={() => copy(data!)}>{m.copy}</Button>
    </div>
  {/if}
</Panel>
{#if !data}
  <Board><Loading lines={8} /></Board>
{:else}
  {const marks = $derived(axis(data.lines.flatMap((line) => line.values)))}
  <Board>
    <ScreenTitle
      title={fill(m.of, { name: m.names[kind].toLocaleLowerCase(i18n.language) })}
      sub={fill(m.range, { place: game.name(data.place), from: date(data.from), to: date(data.to) })}
    >
      <Chips
        label={m.title}
        options={(["12", "36", "120", "0"] as const).map((value) => ({
          value: value as string,
          label: m.spans[value],
        }))}
        value={span}
        onchange={(value) => (span = value)}
      />
      <CountryPicker />
    </ScreenTitle>
    <div class="top">
      <Card>
        <CardTitle title={`${m.compare}: ${named(data.lead)}`}>
          {#each data.lines as line, at (line.place.id)}
            {#if at === 0}<span class="chip t-row" style:color={tone("you")}>{game.name(line.place)}</span>{:else}
              <button
                type="button"
                class="chip t-row"
                style:color={tone(colors[at])}
                title={fill(m.remove, { name: game.name(line.place) })}
                onclick={() => (others = others.filter((id) => id !== line.place.id))}
              >
                {game.name(line.place)} ×
              </button>
            {/if}
          {/each}
          {#if others.length < 3}
            <Select
              label={m.add}
              hideLabel
              options={[{ value: "", label: m.add }, ...countries]}
              value=""
              onchange={(value) => value && (others = [...others, Number(value)])}
            />
          {/if}
        </CardTitle>
        <LineChart
          label={m.compare}
          series={data.lines
            .map((line, at) => ({
              values: line.values.length > 1 ? line.values : [line.values[0] ?? 0, line.values[0] ?? 0],
              tone: colors[at]!,
            }))
            .reverse()}
          min={marks.min}
          max={marks.max}
          ticks={marks.ticks}
          labels={[data.from, data.to].map((day) => f.monthShort(asDate(day)))}
          format={(value) => f.number(value, digits(marks.ticks))}
          height={240}
        />
        {#if data.hundred}<p class="t-detail muted">{fill(m.hundred, { name: named(data.lead) })}</p>{/if}
      </Card>
      <Card>
        <CardTitle title={m.ranking} />
        <p class="t-caption muted">{fill(m.among, { count: data.among })}</p>
        <Table
          label={m.ranking}
          rows={data.ranking}
          id={(row) => row.name}
          onopen={(row) => (location.hash = `/indicator/${row.name}`)}
          columns={[
            { key: "name", label: m.indicator, width: 50, text: (row) => named(row.name) },
            {
              key: "position",
              label: m.position,
              width: 22,
              align: "right",
              text: (row) => fill(m.ordinal, { value: row.position }),
              sort: (row) => row.position,
            },
            {
              key: "year",
              label: m.year,
              width: 28,
              align: "right",
              text: (row) => moved(row.moved),
              tone: (row) => (row.moved > 0 ? "positive" : row.moved < 0 ? "critical" : "muted"),
            },
          ]}
        />
      </Card>
    </div>
    <div class="three">
      <Card>
        <CardTitle title={m.pair} note={m.today} />
        <Scatter
          label={`${named(data.pair.x)}, ${named(data.pair.y)}`}
          points={data.pair.points.map(([, x, y]) => ({
            x: data!.pair.x === "each" ? Math.log(Math.max(1, x)) : x,
            y,
          }))}
          across={named(data.pair.x)}
          up={named(data.pair.y)}
        />
        <p class="t-base body">{strength(data.pair.together)} {m.notCause}</p>
      </Card>
      <Card>
        <CardTitle title={m.governments} />
        {#if data.governments.length}
          <Rows items={data.governments} padding={8}>
            {#snippet row(one)}
              <ItemRow
                title={`${one.person?.you ? i18n.m.votes.race.you : (one.person?.name ?? "")}, ${asDate(one.from).getUTCFullYear()}`}
                text={data!.shown.map((name, at) => `${named(name)} ${f.signed(one.changes[at]!)}`).join(", ")}
                tone={changeTone(data!.shown[0]!, one.changes[0]!)}
              />
            {/snippet}
          </Rows>
          <p class="t-detail muted">{m.during}</p>
        {:else}<p class="t-base muted">{m.noGovernments}</p>{/if}
      </Card>
      <Card>
        <CardTitle title={m.trends} />
        <ul>
          {#each data.trends as one (one.name)}
            {const color = $derived(one.way === 0 ? "warning" : one.way > 0 === one.hurts ? "critical" : "positive")}
            <li>
              <span class="t-row">{named(one.name)}</span>
              <Sparkline values={one.line.length > 1 ? one.line : [0, 0]} tone={color} />
              <span class="t-row" style:color={tone(color)} title={upCloseValue(one.name, one.line.at(-1) ?? 0, "USD")}>
                {one.way > 0 ? m.rising : one.way < 0 ? m.falling : m.still}
              </span>
            </li>
          {/each}
        </ul>
      </Card>
    </div>
  </Board>
{/if}

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .list button {
    min-height: 46px;
    border: 0;
    border-radius: var(--radius-tile);
    background: none;
    padding: 0 var(--space-12);
    display: flex;
    align-items: center;
    gap: var(--space-12);
  }

  .list button:hover,
  .list button[aria-checked="true"] {
    background: var(--raised);
  }

  .push {
    margin-top: auto;
    display: grid;
    gap: var(--space-8);
  }

  .chip {
    border: 1px solid;
    border-radius: var(--radius-pill);
    background: none;
    padding: var(--space-4) var(--space-12);
  }

  .top {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(300px, 1fr);
    gap: var(--gap-cards);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--gap-cards);
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: center;
    gap: var(--space-14);
    padding: var(--space-8) 0;
    border-top: 1px solid var(--line);
  }

  @media (max-width: 1500px) {
    .top {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
