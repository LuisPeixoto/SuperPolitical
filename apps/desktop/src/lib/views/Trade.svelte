<script lang="ts">
  import type { TradeDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Arc } from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import Rows from "../ui/Rows.svelte";
  import Table from "../ui/Table.svelte";
  import { said, treatyOf } from "../world/affairs.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";

  /** What a country sells and buys, and with whom (ECO-08). Amounts are in dollars of a year. */
  const m = $derived(i18n.m.trade);
  const deals = $derived(i18n.m.affairs.trade);
  const lists = $derived(i18n.m.lists);
  type Partner = TradeDetails["partners"][number];
  const label = (id: number) => game.info?.countries[id]?.label ?? [0, 0];
  function arcs(data: TradeDetails): Arc[] {
    const most = Math.max(1, ...data.partners.map((one) => one.sells + one.buys));
    return data.partners.slice(0, 14).map((one) => ({
      from: label(data.place.id),
      to: label(one.place.id),
      tone: one.sells >= one.buys ? "positive" : "party-1",
      weight: (one.sells + one.buys) / most,
      label: `${game.name(one.place)} ${format().compact(one.sells + one.buys)}`,
    }));
  }
  const f = $derived(format());
  const rows = (values: number[], tone: "positive" | "party-1") =>
    values
      .map((value, at) => ({ label: lists.products[at]!, value, text: f.money(value, "USD"), tone }))
      .sort((a, b) => b.value - a.value);
</script>

<CountryView question="trade">
  {#snippet children(data)}
    {const lines = $derived(arcs(data))}
    <div class="screen">
      <div class="main">
        <div class="stage">
          <WorldMap
            label={fill(m.sub, { place: game.name(data.place) })}
            mine={data.place.id}
            arcs={lines}
            onpick={(place) => place.kind === "country" && (game.country = place.id)}
          />
          <div class="title">
            <Panel kind="float">
              <h1 class="t-title">{m.title}</h1>
              <span class="t-caption muted">{fill(m.sub, { place: game.name(data.place) })}</span>
              <CountryPicker />
            </Panel>
          </div>
          <div class="legend">
            <Panel kind="float">
              <Legend
                items={[
                  { label: m.lines.sells, tone: "positive" },
                  { label: m.lines.buys, tone: "party-1" },
                ]}
              />
            </Panel>
          </div>
          <div class="totals">
            <Panel kind="float">
              <div class="row">
                <Figure
                  label={m.exports}
                  value={f.money(
                    data.sells.reduce((a, b) => a + b, 0),
                    "USD",
                  )}
                  valueTone="positive"
                />
                <Figure
                  label={m.imports}
                  value={f.money(
                    data.buys.reduce((a, b) => a + b, 0),
                    "USD",
                  )}
                  valueTone="party-1"
                />
                <Figure
                  label={m.balance}
                  value={f.money(data.sells.reduce((a, b) => a + b, 0) - data.buys.reduce((a, b) => a + b, 0), "USD")}
                  onopen={() => (location.hash = "/indicator/balance")}
                />
              </div>
            </Panel>
          </div>
        </div>
        <div class="products">
          <section>
            <CardTitle title={fill(m.sells, { place: game.name(data.place) })} />
            <Bars rows={rows(data.sells, "positive")} />
          </section>
          <section>
            <CardTitle title={fill(m.buys, { place: game.name(data.place) })} />
            <Bars rows={rows(data.buys, "party-1")} />
          </section>
        </div>
      </div>
      <Panel width={500} label={m.partners}>
        <CardTitle title={m.partners} />
        <Table
          label={m.partners}
          rows={data.partners.slice(0, 12)}
          id={(row: Partner) => String(row.place.id)}
          onopen={(row: Partner) => (game.country = row.place.id)}
          columns={[
            {
              key: "name",
              label: m.partner,
              width: 28,
              text: (row: Partner) => game.name(row.place),
              sort: (row: Partner) => game.name(row.place),
            },
            {
              key: "share",
              label: m.share,
              width: 12,
              align: "right",
              text: (row: Partner) => f.percent(row.share),
              sort: (row: Partner) => row.share,
            },
            {
              key: "sells",
              label: m.mostSold,
              width: 30,
              text: (row: Partner) => (row.mostSold === null ? "" : lists.products[row.mostSold]!),
            },
            {
              key: "buys",
              label: m.mostBought,
              width: 30,
              text: (row: Partner) => (row.mostBought === null ? "" : lists.products[row.mostBought]!),
            },
          ]}
        />
        <KeyValues
          rows={[
            { label: m.openness, value: f.percent(data.openness) },
            { label: m.tariff, value: f.percent(data.tariff, 1) },
            { label: m.invested, value: f.money(data.invested, "USD") },
          ]}
        />
        <CardTitle title={deals.deals} small />
        {const list = $derived([
          ...(data.deals.tables ?? []).map((one) => ({
            key: `table${one.number}`,
            title: `${said(treatyOf(one.kind))}: ${game.name(one.with)}`,
            text: fill(deals.talking, { round: one.round ?? 1 }),
            href: `#/negotiation/${one.number}`,
            tone: "warning" as const,
          })),
          ...data.deals.disputes.map((one) => ({
            key: `dispute${one.number}`,
            title: `${deals.dispute}: ${game.name(one.sides.find((side) => side.id !== data.place.id) ?? one.sides[1])}`,
            text: `${i18n.m.affairs.conflicts.tension}: ${f.number(one.tension)}`,
            href: `#/conflicts/${one.number}`,
            tone: "critical" as const,
          })),
          ...data.deals.hard.map((one) => ({
            key: `hard${one.place.id}`,
            title: `${one.embargo ? deals.embargo : one.given ? deals.given : deals.taken}: ${game.name(one.place)}`,
            text: "",
            href: "#/relations",
            tone: "critical" as const,
          })),
          ...data.deals.treaties.map((one) => ({
            key: `treaty${one.number}`,
            title: `${said(treatyOf(one.kind))}: ${game.name(one.with)}`,
            text: fill(deals.signed, { date: f.monthShort(asDate(one.until)) }),
            href: "#/relations",
            tone: "positive" as const,
          })),
        ])}
        {#if list.length}
          <Rows items={list.slice(0, 5)} label={deals.deals} padding={6} tall>
            {#snippet row(one)}
              <ItemRow title={one.title} text={one.text || undefined} icon="trade" tone={one.tone}>
                <Button size="small" variant="quiet" href={one.href}>{i18n.m.power.open}</Button>
              </ItemRow>
            {/snippet}
          </Rows>
        {:else}<p class="t-detail muted">{deals.none}</p>{/if}
        <CardTitle title={m.prices} note={m.pricesNote} small />
        <KeyValues
          rows={data.prices.map((price, at) => ({
            label: lists.products[at]!,
            value: `${f.number(price)}${data.scarce[at] ? `, ${m.scarce.toLocaleLowerCase()}` : ""}`,
            tone: price > 115 ? "critical" : price < 88 ? "positive" : "ink",
          }))}
        />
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

  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .title,
  .legend,
  .totals {
    position: absolute;
  }

  .title {
    left: 20px;
    top: 18px;
  }

  .legend {
    left: 20px;
    bottom: 16px;
  }

  .totals {
    right: 20px;
    bottom: 16px;
  }

  .row {
    display: flex;
    gap: var(--space-20);
  }

  .products {
    flex: none;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-26);
    padding: var(--space-16) var(--space-20);
    border-top: 1px solid var(--line);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    min-width: 0;
  }

  @media (max-width: 1500px) {
    .totals {
      top: 18px;
      bottom: auto;
    }
  }
</style>
