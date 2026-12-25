<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import type { CompanyInfo, EconomyDetails, EconomyIndicator, IndicatorName } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import Bar from "../ui/Bar.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Icon from "../ui/Icon.svelte";
  import Legend from "../ui/Legend.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { axis, changeOf, changeTone, companyName, digits, riskTone, riskWord, valueOf } from "../world/economy.ts";
  import OpenFigure from "../world/OpenFigure.svelte";
  import { date, people, portrait } from "../world/text.ts";

  /** The economy of a country at a glance: its 19 indicators, its debt, what it makes and whom it deals with (ECO-01, ECO-13). */
  const m = $derived(i18n.m.economy);
  const lists = $derived(i18n.m.lists);
  const lines: { name: "growth" | "inflation" | "idle" | "dollar"; tone: Tone }[] = [
    { name: "growth", tone: "positive" },
    { name: "inflation", tone: "warning" },
    { name: "idle", tone: "party-1" },
    { name: "dollar", tone: "party-2" },
  ];
  const all: { name: EconomyIndicator; opens?: IndicatorName }[] = [
    { name: "nominal", opens: "product" },
    { name: "product", opens: "product" },
    { name: "each", opens: "each" },
    { name: "income", opens: "income" },
    { name: "leastWage" },
    { name: "power" },
    { name: "productivity" },
    { name: "consumption" },
    { name: "savings" },
    { name: "exports" },
    { name: "imports" },
    { name: "balance", opens: "balance" },
    { name: "foreign" },
    { name: "debt", opens: "debt" },
    { name: "inequality", opens: "inequality" },
    { name: "confidence", opens: "confidence" },
  ];
  const paths = (data: EconomyDetails) => axis([...data.debtPaths.tighter, ...data.debtPaths.looser, 0]);
  const year = $derived(game.day === undefined ? 0 : new Date(game.day * 864e5).getUTCFullYear());
</script>

<CountryView question="economy">
  {#snippet children(data)}
    {const money = $derived(data.money.code)}
    {const debt = $derived(paths(data))}
    {const most = $derived(Math.max(1, ...data.partners.flatMap((one) => [one.sells, one.buys])))}
    <Board>
      <ScreenTitle title={fill(m.title, { place: game.name(data.place) })} sub={m.sub}>
        {#if data.inRecession}<Tag text={m.recession} tone="critical" />{/if}
        <CountryPicker />
      </ScreenTitle>
      <div class="four">
        {#each lines as { name, tone: shade } (name)}
          {const told = $derived(data.indicators[name])}
          {const marks = $derived(axis(name === "inflation" ? [...told.trend, data.target] : told.trend))}
          <Card>
            <OpenFigure
              {name}
              label={m.names[name]}
              {told}
              currency={money}
              opens={name}
              note={name === "inflation" ? fill(m.target, { value: format().percent(data.target, 1) }) : undefined}
            />
            <LineChart
              label={m.names[name]}
              series={[{ values: told.trend.length > 1 ? told.trend : [told.value, told.value], tone: shade }]}
              min={marks.min}
              max={marks.max}
              ticks={marks.ticks}
              labels={[i18n.m.units.inTwelve, i18n.m.time.today]}
              format={(value) => format().number(value, digits(marks.ticks))}
              height={128}
              band={name === "inflation"
                ? [Math.max(marks.min, data.target - 1.5), Math.min(marks.max, data.target + 1.5)]
                : undefined}
            />
          </Card>
        {/each}
      </div>
      <div class="three">
        <Card>
          <CardTitle title={m.debt} note={m.debtNote} />
          <LineChart
            label={m.debt}
            series={[
              { values: data.debtPaths.looser, tone: "critical" },
              { values: data.debtPaths.base, tone: "warning" },
              { values: data.debtPaths.tighter, tone: "positive" },
            ]}
            min={debt.min}
            max={debt.max}
            ticks={debt.ticks}
            labels={[String(year), String(year + 5), String(year + 10)]}
            format={(value) => format().percent(value)}
            height={170}
          />
          <Legend
            items={[
              { key: "looser", tone: "critical" as Tone },
              { key: "base", tone: "warning" as Tone },
              { key: "tighter", tone: "positive" as Tone },
            ].map(({ key, tone: shade }) => ({
              label: fill(m.paths[key as keyof typeof m.paths], {
                value: format().percent(data.debtPaths[key as "base"].at(-1)!),
              }),
              tone: shade,
            }))}
          />
        </Card>
        <Card>
          <CardTitle title={m.sectors} note={fill(m.sectorsNote, { money })} />
          <Bars
            rows={[...data.sectors]
              .sort((a, b) => b.output - a.output)
              .map((one) => ({
                label: lists.sectors[one.sector]!,
                value: one.share,
                text: `${format().money(one.output, money)}, ${format().percent(one.share)}`,
              }))}
          />
        </Card>
        <Card>
          <CardTitle title={m.partners} note={m.partnersNote} />
          <ul class="partners">
            {#each data.partners.slice(0, 7) as one (one.place.id)}
              <li>
                <span class="t-caption name">{game.name(one.place)}</span>
                <span class="pair">
                  <Bar value={(one.sells / most) * 100} tone="positive" /><Bar
                    value={(one.buys / most) * 100}
                    tone="party-1"
                  />
                </span>
                <span class="t-caption numbers" style:color={tone(one.sells >= one.buys ? "positive" : "critical")}>
                  {format().signed((one.sells - one.buys) / 1e9)}
                </span>
              </li>
            {/each}
          </ul>
          <Legend
            items={[
              { label: m.sells, tone: "positive" },
              { label: m.buys, tone: "party-1" },
            ]}
          />
        </Card>
      </div>
      <div class="two">
        <Card>
          <CardTitle title={m.all} />
          <ul class="grid">
            {#each all as { name, opens } (name)}
              {const told = $derived(data.indicators[name])}
              <li>
                <svelte:element
                  this={opens ? "a" : "div"}
                  class="cell"
                  href={opens ? `#/indicator/${opens}` : undefined}
                  title={opens ? fill(i18n.m.nav.openNumber, { name: m.names[name] }) : undefined}
                >
                  <span class="t-caption muted">{m.names[name]}</span>
                  <strong class="t-row numbers">{valueOf(name, told.value, money)}</strong>
                  <span class="t-caption numbers" style:color={tone(changeTone(name, told.change))}>
                    {changeOf(name, told) ?? ""}
                  </span>
                </svelte:element>
              </li>
            {/each}
          </ul>
        </Card>
        <Card>
          <CardTitle title={m.companies} note={fill(m.counted, { count: people(data.count) })} />
          {#if data.companies.length}
            <Table
              label={m.companies}
              rows={data.companies}
              id={(row: CompanyInfo) => String(row.id)}
              onopen={() => (location.hash = "/companies")}
              columns={[
                { key: "name", label: i18n.m.companies.name, width: 38, text: companyName, icon: firm },
                {
                  key: "sector",
                  label: i18n.m.companies.sector,
                  width: 27,
                  text: (row: CompanyInfo) => lists.sectors[row.sector]!,
                },
                {
                  key: "revenue",
                  label: i18n.m.companies.revenue,
                  width: 21,
                  align: "right",
                  text: (row: CompanyInfo) => format().money(row.revenue, money),
                },
                {
                  key: "risk",
                  label: i18n.m.companies.risk,
                  width: 14,
                  align: "right",
                  text: (row: CompanyInfo) => riskWord(row.risk),
                  tone: (row: CompanyInfo) => riskTone(row.risk),
                },
              ]}
            />
          {:else}<p class="t-detail muted">{i18n.m.companies.none}</p>{/if}
          {#if data.banker}
            <a class="banker" href="#/bank">
              <PersonRow
                person={portrait(data.banker.person)}
                name={data.banker.person.name}
                role={m.banker}
                note={fill(i18n.m.bank.chief, { year: date(data.banker.until).split(" ").at(-1)! })}
              />
            </a>
          {/if}
        </Card>
      </div>
    </Board>
  {/snippet}
</CountryView>
{#snippet firm()}<Icon name="business" size={15} />{/snippet}

<style>
  .four,
  .three,
  .two {
    display: grid;
    gap: var(--gap-cards);
  }

  .four {
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
  }

  .three {
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
  }

  .two {
    grid-template-columns: repeat(auto-fit, minmax(480px, 1fr));
  }

  .partners {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--space-8);
  }

  .partners li {
    display: grid;
    grid-template-columns: minmax(0, 110px) 1fr 52px;
    align-items: center;
    gap: var(--space-10);
  }

  .partners .numbers {
    text-align: right;
  }

  .name {
    overflow-wrap: anywhere;
  }

  .pair {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--space-4) var(--space-16);
  }

  .cell {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-8) 0;
    border-top: 1px solid var(--line);
    color: inherit;
    text-decoration: none;
    min-height: 62px;
  }

  a.cell:hover strong {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .banker {
    color: inherit;
    text-decoration: none;
    border-top: 1px solid var(--line);
    padding-top: var(--space-10);
  }
</style>
