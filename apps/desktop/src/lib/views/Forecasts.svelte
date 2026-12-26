<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import type { Fan, ForecastAnswer, ForecastDetails } from "../engine/horizon.ts";
  import type { Tool } from "../engine/lives.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ChipSet from "../ui/ChipSet.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { axis, digits } from "../world/economy.ts";

  /** Copies of the game that test an idea, with what they assume and how far they may be wrong (REL-06). */
  const m = $derived(i18n.m.horizon.forecasts);
  const f = $derived(format());
  type Event = keyof typeof m.events;
  const events: Event[] = ["drought", "oil", "war", "strike"];
  let rate = $state<number | null>(null);
  let tax = $state<number | null>(null);
  let works = $state(100);
  let also = $state<Event[]>([]);
  let extra = $state.raw<Tool[]>([]);
  let years = $state(2);
  let copies = $state(8);
  let policy = $state(0);
  let told = $state.raw<ForecastDetails>({ running: false, answer: null });
  let problem = $state("");
  let border = $state<number | null>(null);
  const country = $derived(game.subject);

  // The interest of today, and the neighbour that a war would be with.
  $effect(() => {
    const id = country;
    void ask("bank", { country: id }).then((bank) => {
      if (id === country) policy = bank.policy;
    });
    void ask("conflicts", { country: id, number: null } as never)
      .then((found) => {
        const { list } = found as { list: { sides: { id: number }[]; inside: boolean }[] };
        const mine = list.find((one) => !one.inside && one.sides.some((side) => side.id === id));
        border = mine?.sides.find((side) => side.id !== id)?.id ?? null;
      })
      .catch(() => (border = null));
  });
  // What the copies said the last time is still there when the screen opens, and the ones that run are followed.
  $effect(() => {
    let old = false;
    let timer: ReturnType<typeof setTimeout>;
    const look = async () => {
      const found = await ask("forecast", {}).catch(() => null);
      if (old || !found) return;
      told = found;
      if (found.refused) problem = i18n.m.power.refusals[found.refused as "notNow"] ?? found.refused;
      if (found.running) timer = setTimeout(look, 400);
    };
    void ticket;
    void look();
    return () => {
      old = true;
      clearTimeout(timer);
    };
  });
  let ticket = $state(0);
  const law = (number: number) => power.rules?.laws.find((one) => one.number === number);
  /** A law with its first value somewhere between its least (0) and its most (1). */
  function lawTool(number: number, part: number): Tool[] {
    const rule = law(number);
    if (!rule) return [];
    const values = rule.parameters.map((parameter, at) =>
      at === 0
        ? parameter.least + Math.round(((parameter.most - parameter.least) * part) / parameter.step) * parameter.step
        : parameter.start,
    );
    return [{ tool: "law", country, law: number, values }];
  }
  const profit = $derived(law(3)?.parameters[0]);
  const wanted = $derived.by((): Tool[] => {
    const list: Tool[] = [...extra];
    if (rate !== null) list.push({ tool: "rate", country, value: Math.round(rate * 100) });
    if (tax !== null && profit) list.push({ tool: "law", country, law: 3, values: [tax] });
    if (works !== 100) list.push({ tool: "spending", country, area: 3, percent: works });
    if (also.includes("drought")) list.push({ tool: "disaster", country, kind: 0 });
    if (also.includes("oil")) list.push({ tool: "price", product: 1, percent: 200 });
    if (also.includes("war") && border !== null) list.push({ tool: "war", one: country, other: border });
    if (also.includes("strike")) list.push({ tool: "strike", country });
    return list;
  });
  const seconds = $derived(
    Math.max(
      2,
      Math.round(
        ((years * 365 * copies * (wanted.length ? 2 : 1) * Math.max(4000, game.pulse.cost ?? 6000)) / 1e6 / 4) * 1.3,
      ),
    ),
  );
  async function run() {
    problem = "";
    try {
      await ask("beginForecast", { country, changes: wanted, years, copies });
      ticket += 1;
    } catch (error) {
      problem = (error as Error).message;
    }
  }
  function clear() {
    [rate, tax, works, also, extra] = [null, null, 100, [], []];
  }
  /** The eight questions a forecast must answer, each one as the change it stands for. */
  function prepare(at: number) {
    clear();
    if (at === 0 && profit) tax = profit.most;
    if (at === 1) rate = Math.max(0, policy - 3);
    if (at === 2) extra = lawTool(62, 1);
    if (at === 3) works = 130;
    if (at === 4) also = ["war"];
    if (at === 5) extra = lawTool(40, 1);
    if (at === 6) [works, rate, extra] = [120, Math.max(0, policy - 1.5), lawTool(6, 1)];
    if (at === 7) extra = lawTool(43, 1);
    void run();
  }
  const answer = $derived(told.answer);
  const end = $derived(answer ? asDate(answer.today + answer.years * 365).getUTCFullYear() : 0);
  const heads: Tone[] = ["positive", "warning", "critical", "you"];
  /** What went, what may come, and where one becomes the other. */
  function chart(one: ForecastAnswer, track: number) {
    const past = one.past[track]!.length > 1 ? one.past[track]! : [one.past[track]![0] ?? 0, one.past[track]![0] ?? 0];
    const now = past.at(-1)!;
    const fan = one.fans[track]!;
    const line = (at: 0 | 1 | 2) => [now, ...fan.map((month) => month[at])];
    const marks = axis([...past, ...line(0), ...line(2)], 3);
    return {
      past,
      marks,
      fan: { from: past.length / (past.length + fan.length), low: line(0), middle: line(1), high: line(2) },
    };
  }
  const last = (one: ForecastAnswer, track: number): Fan => one.fans[track]!.at(-1) ?? [0, 0, 0];
  const futures = $derived.by(() => {
    if (!answer) return [];
    const [product, dollar, poverty] = [last(answer, 4), last(answer, 5), last(answer, 6)];
    const grown = (value: number) => `${f.signed(value - 100)}%`;
    const price = (value: number) => f.money(value, answer.coin, 2);
    return [
      { label: m.rows[0]!, values: product.map(grown) },
      // A more expensive dollar and more poverty are the bad side.
      ...(answer.coin === "USD" ? [] : [{ label: m.rows[1]!, values: [...dollar].reverse().map(price) }]),
      { label: m.rows[2]!, values: [...poverty].reverse().map((value) => f.percent(value, 1)) },
    ];
  });
  const sure = $derived(answer ? (answer.confidence > 62 ? 2 : answer.confidence > 38 ? 1 : 0) : 0);
</script>

<Panel width={420} label={m.idea}>
  <CardTitle title={m.idea} />
  <p class="t-base body">{m.ideaText}</p>
  <CountryPicker />
  <CardTitle title={m.changes} small />
  <Slider
    label={m.rate}
    value={rate ?? policy}
    max={Math.max(30, Math.ceil(policy * 2))}
    step={0.25}
    text={rate === null ? `${f.percent(policy, 2)}, ${m.asNow}` : f.percent(rate, 2)}
    oninput={(value) => (rate = value)}
  />
  {#if profit}
    <Slider
      label={m.tax}
      value={tax ?? profit.start}
      min={profit.least}
      max={profit.most}
      step={profit.step}
      text={tax === null ? m.asNow : f.percent(tax / 1000)}
      oninput={(value) => (tax = value)}
    />
  {/if}
  <Slider
    label={m.works}
    value={works}
    min={40}
    max={200}
    step={5}
    text={works === 100 ? m.asNow : `${f.signed(works - 100, 0)}%`}
    oninput={(value) => (works = value)}
  />
  <span class="t-base muted">{m.also}</span>
  <ChipSet
    label={m.also}
    options={events
      .filter((name) => name !== "war" || border !== null)
      .map((name) => ({ value: name, text: m.events[name], label: m.events[name] }))}
    values={also}
    onchange={(names) => (also = names as Event[])}
  />
  <CardTitle title={m.how} small />
  <Select
    label={m.years}
    options={[1, 2, 3, 4].map((count) => ({
      value: String(count),
      label: String(asDate((game.day ?? 0) + count * 365).getUTCFullYear()),
    }))}
    value={String(years)}
    onchange={(value) => (years = Number(value))}
  />
  <Select
    label={m.copies}
    options={[4, 8, 16, 32].map((count) => ({ value: String(count), label: f.plural(m.copiesOf, count) }))}
    value={String(copies)}
    onchange={(value) => (copies = Number(value))}
  />
  <KeyValues
    rows={[
      { label: m.time, value: f.plural(m.seconds, seconds) },
      ...(answer
        ? [{ label: m.confidence, value: m.levels[sure]!, tone: (["critical", "warning", "positive"] as const)[sure] }]
        : []),
    ]}
  />
  <div class="run">
    {#if told.running}
      <Meter
        label={fill(m.running, { done: told.done ?? 0, copies: told.copies ?? copies })}
        value={((told.done ?? 0) * 100) / Math.max(1, told.copies ?? copies)}
        text=""
        tone="you"
      />
      <Button
        full
        onclick={async () => {
          await ask("stopForecast", {});
          ticket += 1;
        }}
      >
        {m.stop}
      </Button>
    {:else}
      <Button variant="primary" size="large" full onclick={run}>{answer ? m.again : m.run}</Button>
    {/if}
    {#if problem}<p class="t-detail warn" role="alert">{problem}</p>{/if}
  </div>
</Panel>
<Board>
  <ScreenTitle
    title={answer ? fill(m.title, { year: end }) : m.first}
    sub={answer ? f.plural(m.sub, answer.copies) : m.empty}
  />
  {#if answer}
    <div class="pair">
      {#each m.tracks as title, track (track)}
        {const told = $derived(chart(answer, track))}
        {const fan = $derived(last(answer, track))}
        {const text = $derived((value: number) => f.percent(value, digits(told.marks.ticks) + 1))}
        <Card>
          <CardTitle {title}>
            <strong class="t-card-title" style:color={tone(heads[track])}>
              {fill(m.then, { value: text(fan[1]), year: end })}
            </strong>
          </CardTitle>
          <LineChart
            label={title}
            series={[{ values: told.past, tone: "ink" }]}
            min={told.marks.min}
            max={told.marks.max}
            ticks={told.marks.ticks}
            labels={[
              f.monthShort(asDate(answer.today - told.past.length * 30)),
              i18n.m.time.today,
              f.monthShort(asDate(answer.today + answer.years * 365)),
            ]}
            format={(value) => f.percent(value, digits(told.marks.ticks))}
            fan={told.fan}
            height={180}
          />
          <p class="t-detail body">
            {fill(m.between, { low: text(fan[0]), high: text(fan[2]) })}
            {answer.moved
              ? fill(m.moves, { value: fill(i18n.m.lives.free.points, { value: f.signed(answer.moved[track]![1]) }) })
              : ""}
          </p>
        </Card>
      {/each}
    </div>
  {:else}<EmptyState title={m.first} text={m.empty} icon="statistics" />{/if}
  <div class="pair">
    <Card>
      <CardTitle title={m.ready} />
      <Rows items={m.asks} padding={8}>
        {#snippet row(ask, at)}
          <ItemRow title={ask[0]!} text={ask[1]}>
            <Button size="small" disabled={told.running || (at === 4 && border === null)} onclick={() => prepare(at)}>
              {m.test}
            </Button>
          </ItemRow>
        {/snippet}
      </Rows>
    </Card>
    {#if answer}
      <div class="stack">
        <Card>
          <CardTitle title={m.checks} />
          <Rows items={answer.counts.slice(0)} padding={8}>
            {#snippet row(count, at)}
              <ItemRow
                title={m.counts[at]!}
                text={fill(m.countOf, { count, copies: answer.copies })}
                tag={f.percent((count * 100) / answer.copies)}
                tone={at < 2 ? "you" : count * 2 > answer.copies ? "critical" : "positive"}
              />
            {/snippet}
          </Rows>
        </Card>
        <Card>
          <CardTitle title={m.futures} />
          <Table
            label={m.futures}
            rows={futures}
            id={(row) => row.label}
            rowHeight={40}
            columns={[
              { key: "what", label: "", width: 34, text: (row) => row.label },
              ...m.future.map((label, at) => ({
                key: label,
                label,
                width: 22,
                align: "right" as const,
                text: (row: { values: string[] }) => row.values[at] ?? "",
              })),
            ]}
          />
          <p class="t-detail muted">{fill(m.premises, { oil: f.money(answer.oil, "USD") })}</p>
        </Card>
      </div>
    {/if}
  </div>
</Board>

<style>
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(380px, 1fr));
    gap: var(--gap-cards);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .run {
    margin-top: auto;
    padding-top: var(--space-12);
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .warn {
    color: var(--warning);
  }
</style>
