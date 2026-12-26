<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import Ring from "../charts/Ring.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { BudgetDetails, EventInfo } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Bar from "../ui/Bar.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import Stepper from "../ui/Stepper.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import Figures from "../world/Figures.svelte";
  import { axis, digits } from "../world/economy.ts";
  import EventList from "../world/EventList.svelte";
  import { date } from "../world/text.ts";

  /** Where the money of a government comes from, where it goes and what it owes (ECO-02, ECO-03, ECO-09, ECO-14). */
  const m = $derived(i18n.m.budget);
  const lists = $derived(i18n.m.lists);
  const icons = [
    "health",
    "education",
    "social",
    "infrastructure",
    "defense",
    "safety",
    "government",
    "statistics",
  ] as const;
  const shades: Tone[] = ["positive", "party-1", "warning", "party-2", "undecided", "party-3"];
  let decisions = $state.raw<EventInfo[]>([]);
  const followDecisions = follow<EventInfo[]>((found) => {
    decisions = found.filter((event) => [15, 16, 17, 18].includes(event.kind));
  });
  $effect(() => {
    void game.month;
    const id = game.subject;
    followDecisions(String(id), () => ask("events", { kind: "country", id, limit: 40, only: ["economy", "years"] }));
  });
  /** Only the head of the government moves the money, up to 15% of each area in a year. */
  const mine = $derived(
    power.can("budget") && power.office?.level === "nation" && power.office.country === game.subject,
  );
  const amount = (data: BudgetDetails, value: number) => format().money(value, data.money.code);
  const signed = (data: BudgetDetails, value: number) =>
    `${value > 0 ? "+" : ""}${format().money(value, data.money.code)}`;
</script>

<CountryView question="budget">
  {#snippet children(data)}
    {const missing = $derived(data.deficit > 0)}
    {const most = $derived(Math.max(1, ...data.areas.map((one) => one.own)))}
    {const result = $derived(axis([...data.result, 0]))}
    {const abroad = $derived(data.debt.abroad)}
    <div class="screen">
      <Board>
        <ScreenTitle
          title={fill(m.title, { place: game.name(data.place) })}
          sub={fill(m.sub, { date: date(data.next).split(" ").slice(0, 2).join(" ") })}
        >
          <Figures>
            <Figure label={m.revenue} value={amount(data, data.revenue)} />
            <Figure label={m.spending} value={amount(data, data.spending)} />
            <Figure
              label={missing ? m.deficit : m.surplus}
              value={amount(data, Math.abs(data.deficit))}
              change={`${format().percent(Math.abs(data.deficitShare), 1)} ${i18n.m.units.ofProduct}`}
              valueTone={missing ? "warning" : "positive"}
              onopen={() => (location.hash = "/indicator/deficit")}
            />
          </Figures>
          <CountryPicker />
        </ScreenTitle>
        <div class="columns">
          <Card>
            <CardTitle title={m.areas} note={m.areasNote} />
            <table>
              <thead>
                <tr class="t-caption">
                  <th scope="col">{m.area}</th><th scope="col" class="weight">{m.weight}</th>
                  <th scope="col" class="right">{m.now}</th><th scope="col" class="right">{m.change}</th>
                  <th scope="col" class="right">{m.local}</th>
                </tr>
              </thead>
              <tbody>
                {#each data.areas as one (one.area)}
                  {const change = $derived(one.own - one.before)}
                  <tr class="t-row">
                    <th scope="row">
                      <span class="area"><Icon name={icons[one.area]!} size={17} />{lists.areas[one.area]}</span>
                    </th>
                    <td class="weight"><Bar value={(one.own / most) * 100} tone="you" size="large" /></td>
                    <td class="right numbers">
                      {#if mine}
                        <Stepper
                          label={lists.areas[one.area]!}
                          value={power.office?.moved[one.area] ?? 0}
                          text={amount(data, one.own)}
                          min={-150}
                          max={150}
                          step={25}
                          onchange={(value) =>
                            power.act({
                              do: "budget",
                              area: one.area,
                              change: value - (power.office?.moved[one.area] ?? 0),
                            })}
                        />
                      {:else}{amount(data, one.own)}{/if}
                    </td>
                    <td
                      class="right numbers"
                      style:color={tone(change > 0 ? "positive" : change < 0 ? "critical" : "muted")}
                    >
                      {change ? signed(data, change) : "0"}
                    </td>
                    <td class="right numbers muted">{amount(data, one.regions + one.towns)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </Card>
          <div class="stack">
            <Card>
              <CardTitle title={m.from} />
              <div class="ring">
                <Ring
                  label={m.from}
                  title={format().compact(data.revenue)}
                  sub={data.money.code}
                  parts={data.taxes.map((one, at) => ({ value: one.amount, tone: shades[at]! }))}
                />
                <Legend
                  items={data.taxes.map((one, at) => ({
                    label: lists.taxes[at]!,
                    tone: shades[at]!,
                    note: format().compact(one.amount),
                  }))}
                />
              </div>
            </Card>
            <Card>
              <CardTitle title={m.mandatory} />
              <Bars
                rows={(["pensions", "interest", "regions", "towns"] as const).map((key, at) => ({
                  label: m.mandatoryAre[key],
                  value: data.mandatory[key],
                  text: amount(data, data.mandatory[key]),
                  tone: (["party-1", "critical", "party-2", "party-2"] as const)[at],
                }))}
              />
            </Card>
          </div>
        </div>
        <div class="columns">
          <Card>
            <CardTitle title={m.after} note={m.afterNote} />
            <LineChart
              label={m.after}
              series={[
                {
                  values: data.result.length > 1 ? data.result : [-data.deficitShare, -data.deficitShare],
                  tone: "warning",
                },
              ]}
              min={result.min}
              max={result.max}
              ticks={result.ticks}
              labels={data.months.length > 1
                ? [data.months[0]!, data.months.at(-1)!].map((day) => format().monthShort(asDate(day)))
                : [i18n.m.time.today]}
              format={(value) => format().percent(value, digits(result.ticks))}
              height={170}
            />
          </Card>
          <Card>
            <CardTitle title={m.rates} />
            <Bars
              tone="you"
              most={60}
              rows={data.taxes.map((one, at) => ({
                label: lists.taxes[at]!,
                value: one.rate,
                text: format().percent(one.rate, 1),
              }))}
            />
          </Card>
        </div>
      </Board>
      <Panel width={330} label={m.debt}>
        <CardTitle title={m.debt} />
        <KeyValues
          rows={[
            { label: m.total, value: `${format().percent(data.debt.share)} ${i18n.m.units.ofProduct}` },
            { label: m.cost, value: `${format().percent(data.debt.rate, 1)} ${i18n.m.units.aYear}`, tone: "warning" },
            { label: m.risk, value: format().percent(data.debt.premium, 1) },
            {
              label: m.rating,
              value: lists.ratings[data.debt.notch]!,
              tone: data.debt.notch < 10 ? "positive" : data.debt.notch < 16 ? "warning" : "critical",
            },
            { label: m.families, value: amount(data, data.debt.families) },
            { label: abroad > 0 ? m.abroad : m.lent, value: amount(data, Math.abs(abroad)) },
            { label: m.reserves, value: format().money(data.debt.reserves, "USD"), tone: "positive" },
            { label: m.sold, value: amount(data, data.debt.sold) },
          ]}
        />
        <CardTitle title={m.history} small />
        {#if decisions.length}<EventList events={decisions.slice(0, 8)} short />{:else}
          <p class="t-detail muted">{m.noHistory}</p>
        {/if}
      </Panel>
    </div>
  {/snippet}
</CountryView>

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .columns {
    display: grid;
    grid-template-columns: minmax(0, 5fr) minmax(0, 4fr);
    gap: var(--gap-cards);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    min-width: 0;
  }

  .ring {
    display: flex;
    align-items: center;
    gap: var(--space-20);
    flex-wrap: wrap;
  }

  .ring > :global(:last-child) {
    flex: 1;
    min-width: 190px;
  }

  table {
    width: 100%;
    flex: 1;
    border-collapse: collapse;
  }

  thead th {
    color: var(--muted);
    font-weight: 400;
    text-align: left;
    padding-bottom: var(--space-6);
  }

  tbody th {
    font-weight: 400;
    text-align: left;
  }

  tbody tr > * {
    border-top: 1px solid var(--line);
    padding: var(--space-8) var(--space-10) var(--space-8) 0;
  }

  thead .right,
  .right {
    text-align: right;
  }

  .area {
    display: flex;
    align-items: center;
    gap: var(--space-8);
  }

  .weight {
    width: 24%;
  }

  @media (max-width: 1500px) {
    .weight {
      display: none;
    }
  }
</style>
