<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { BankDetails, CompanyInfo, EventInfo } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Meter from "../ui/Meter.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import Board from "../shell/Board.svelte";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import Figures from "../world/Figures.svelte";
  import { axis, companyName, digits, riskTone, riskWord } from "../world/economy.ts";
  import EventList from "../world/EventList.svelte";
  import { portrait } from "../world/text.ts";

  /** Who takes care of the money of a country, what they decided and what it did (ECO-04, ECO-05). */
  const m = $derived(i18n.m.bank);
  let decisions = $state.raw<EventInfo[]>([]);
  const followDecisions = follow<EventInfo[]>((found) => (decisions = found));
  let users = $state.raw<number[]>([]);
  $effect(() => {
    void game.month;
    // The decisions of a shared currency are written in its largest country.
    const id = users[0] ?? game.subject;
    followDecisions(String(id), () => ask("events", { kind: "country", id, limit: 6, only: ["rates"] }));
  });
  const largest = (places: { id: number }[]) => {
    const size = (id: number) => game.info?.countries[id]?.room ?? 0;
    return places.map((place) => place.id).sort((a, b) => size(b) - size(a));
  };
  const f = $derived(format());
  const w = $derived(i18n.m.horizon.bank);
  const mine = $derived(power.office?.level === "nation" && power.office.governs && game.home === game.subject);
  /** Thin capital and loans that are not paid are what breaks banks. */
  const crisis = (data: BankDetails) =>
    Math.min(
      95,
      Math.max(1, 3 + Math.max(0, 11 - data.capital) * 7 + Math.max(0, data.unpaid[0] + data.unpaid[1] - 6) * 2.4),
    );
</script>

<CountryView question="bank">
  {#snippet children(data)}
    {const marks = $derived(axis([...data.policies, ...data.inflations, data.target, 0]))}
    {const dollar = $derived(axis(data.dollar.trend))}
    {const banker = $derived(data.banker)}
    {const seen = $derived(data.months.length > 1)}
    <div class="screen" {@attach () => void (users = largest(data.users))}>
      {#if banker}
        <Panel width={360} edge="right" label={i18n.m.nav.bank}>
          <Portrait person={portrait(banker.person)} name={banker.person.name} shape="photo" size={324} height={300} />
          <div>
            <h2 class="t-card-title"><a href="#/person/{banker.person.id}">{banker.person.name}</a></h2>
            <p class="t-caption muted">{fill(m.chief, { year: String(asDate(banker.until).getUTCFullYear()) })}</p>
          </div>
          <KeyValues
            rows={[
              { label: m.stance, value: m.stances[banker.hardness < 38 ? 0 : banker.hardness < 62 ? 1 : 2]! },
              {
                label: m.independence,
                value: fill(i18n.m.units.ofHundred, { value: f.number(banker.independence) }),
                tone: banker.independence > 60 ? "positive" : "warning",
              },
              {
                label: m.credibility,
                value: fill(i18n.m.units.ofHundred, { value: f.number(banker.credibility) }),
                tone: banker.credibility > 60 ? "positive" : banker.credibility > 35 ? "warning" : "critical",
              },
            ]}
          />
          {#if mine}
            <p class="t-detail warning">{w.warn}</p>
            <div class="talk">
              <Button
                variant="primary"
                full
                busy={horizon.busy}
                onclick={() => horizon.venture({ venture: "banker", how: 0 }, w.talked)}
              >
                {w.talk}
              </Button>
              <Button
                full
                busy={horizon.busy}
                onclick={() => horizon.venture({ venture: "banker", how: 1 }, w.criticized)}
              >
                {w.criticize}
              </Button>
            </div>
          {/if}
          <CardTitle title={m.decisions} small />
          {#if decisions.length}<EventList events={decisions} short />{:else}
            <p class="t-detail muted">{m.noDecisions}</p>
          {/if}
        </Panel>
      {/if}
      <Board>
        <ScreenTitle
          title={m.title}
          sub={data.users.length > 1
            ? f.plural(m.shared, data.users.length)
            : fill(m.of, { place: game.name(data.place) })}
        >
          <Figures>
            <Figure
              label={m.policy}
              value={f.percent(data.policy, 2)}
              onopen={() => (location.hash = "/indicator/policy")}
            />
            <Figure
              label={m.inflation}
              value={f.percent(data.inflation, 1)}
              change={fill(i18n.m.economy.target, { value: f.percent(data.target, 1) })}
              onopen={() => (location.hash = "/indicator/inflation")}
            />
            <Figure label={m.real} value={f.percent(data.real, 1)} />
            <Figure label={m.reserves} value={f.money(data.reserves, "USD")} />
          </Figures>
          <CountryPicker />
        </ScreenTitle>
        <div class="top">
          <Card>
            <CardTitle title={m.lines}>
              <Legend
                items={[
                  { label: m.policy, tone: "party-1" },
                  { label: m.inflation, tone: "warning" },
                ]}
              />
            </CardTitle>
            <LineChart
              label={m.lines}
              series={[
                { values: seen ? data.policies : [data.policy, data.policy], tone: "party-1" },
                { values: seen ? data.inflations : [data.inflation, data.inflation], tone: "warning" },
              ]}
              min={marks.min}
              max={marks.max}
              ticks={marks.ticks}
              labels={seen
                ? [data.months[0]!, data.months.at(-1)!].map((day) => f.monthShort(asDate(day)))
                : [i18n.m.time.today]}
              format={(value) => f.percent(value, digits(marks.ticks))}
              band={[Math.max(marks.min, data.target - 1.5), Math.min(marks.max, data.target + 1.5)]}
              height={250}
            />
          </Card>
          <Card>
            <CardTitle title={m.parts} note={m.partsNote} />
            <Bars
              rows={data.parts.map((value, at) => ({
                label: i18n.m.lists.basket[at]!,
                value,
                text: f.signed(value),
                tone: value > 0 ? "warning" : "positive",
              }))}
            />
            <KeyValues rows={[{ label: m.expected, value: f.percent(data.expected, 1) }]} />
          </Card>
        </div>
        <div class="three">
          <Card>
            <CardTitle title={m.money} />
            <KeyValues
              rows={[
                { label: m.requirement, value: f.percent(data.requirement, 1) },
                { label: m.lending, value: f.percent(data.lending, 1) },
                { label: m.circulating, value: `${f.percent(data.circulating)} ${i18n.m.units.ofProduct}` },
                { label: w.deposits, value: `${f.percent(data.deposits)} ${i18n.m.units.ofProduct}` },
                { label: m.credit, value: `${f.percent(data.credit)} ${i18n.m.units.ofProduct}` },
                {
                  label: m.familiesUnpaid,
                  value: f.percent(data.unpaid[0], 1),
                  tone: data.unpaid[0] > 4 ? "critical" : "ink",
                },
                {
                  label: m.companiesUnpaid,
                  value: f.percent(data.unpaid[1], 1),
                  tone: data.unpaid[1] > 4 ? "critical" : "ink",
                },
              ]}
            />
          </Card>
          <Card>
            <CardTitle
              title={m.exchange}
              note={data.money.code === "USD"
                ? undefined
                : fill(m.forDollar, { value: f.money(data.dollar.value, data.money.code, 2) })}
            />
            {#if data.money.code === "USD"}<p class="t-detail muted">{m.noExchange}</p>{:else}
              <LineChart
                label={m.exchange}
                series={[
                  {
                    values: data.dollar.trend.length > 1 ? data.dollar.trend : [data.dollar.value, data.dollar.value],
                    tone: "party-2",
                  },
                ]}
                min={dollar.min}
                max={dollar.max}
                ticks={dollar.ticks}
                labels={[i18n.m.units.inTwelve, i18n.m.time.today]}
                format={(value) => f.number(value, digits(dollar.ticks))}
                height={150}
              />
            {/if}
            <p class="t-detail body">{f.plural(m.reservesLast, Math.round(data.reservesInMonths))}</p>
            {#if data.reforms}<p class="t-detail warning">{f.plural(m.reforms, data.reforms)}</p>{/if}
            {#if mine}
              <ItemRow title={w.sell} text={w.sellText}>
                <Button
                  size="small"
                  busy={horizon.busy}
                  onclick={() => horizon.venture({ venture: "banker", how: 2 }, w.soldReserves)}
                >
                  {w.sell}
                </Button>
              </ItemRow>
            {/if}
          </Card>
          <Card>
            <CardTitle title={m.banks} />
            {#if data.banks.length}
              <Table
                label={m.banks}
                rows={data.banks.slice(0, 6)}
                id={(row: CompanyInfo) => String(row.id)}
                columns={[
                  { key: "name", label: m.bankName, width: 50, text: companyName },
                  {
                    key: "capital",
                    label: m.capital,
                    width: 25,
                    align: "right",
                    text: (row: CompanyInfo) => f.percent(row.capital ?? 0, 1),
                  },
                  {
                    key: "risk",
                    label: m.risk,
                    width: 25,
                    align: "right",
                    text: (row: CompanyInfo) => riskWord(row.risk),
                    tone: (row: CompanyInfo) => riskTone(row.risk),
                  },
                ]}
              />
            {:else}<p class="t-detail muted">{m.noBanks}</p>{/if}
            {const danger = $derived(crisis(data))}
            <Meter
              label={w.crisis}
              value={danger}
              text={f.percent(danger)}
              tone={danger > 30 ? "critical" : danger > 12 ? "warning" : "positive"}
            />
            {#if danger > 12}<p class="t-detail warning">{w.clients}</p>{/if}
            <p class="t-detail body end">{fill(m.allBanks, { value: f.percent(data.capital, 1) })}</p>
          </Card>
        </div>
      </Board>
    </div>
  {/snippet}
</CountryView>

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  h2 a {
    color: inherit;
    text-decoration: none;
  }

  h2 a:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .top {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: var(--gap-cards);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--gap-cards);
  }

  .talk {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
    gap: var(--space-8);
  }

  .warning {
    color: var(--warning);
  }

  .end {
    margin-top: auto;
  }
</style>
