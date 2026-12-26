<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import Ring from "../charts/Ring.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { AssetDetails, MarketDetails } from "../engine/horizon.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import DecisionCard from "../ui/DecisionCard.svelte";
  import Figure from "../ui/Figure.svelte";
  import Legend from "../ui/Legend.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import { tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { axis, companyName, digits, riskWord } from "../world/economy.ts";
  import Figures from "../world/Figures.svelte";
  import { assetName, kinds, shares, told } from "../world/horizon.ts";

  /** What is bought and sold every day, and what the player owns (ECO-11, ECO-12). */
  const m = $derived(i18n.m.horizon.market);
  const f = $derived(format());
  let chosen = $state<{ kind: number; which: number } | null>(null);
  let span = $state("1");
  let part = $state(20);
  let detail = $state.raw<{ key: string; asset: AssetDetails | null } | null>(null);
  const followAsset = follow<{ key: string; asset: AssetDetails | null }>((found) => (detail = found));
  const LINED = new Set<number>([kinds.share, kinds.good, kinds.coin, kinds.property, kinds.linked, kinds.fixed]);
  function first(data: MarketDetails) {
    return { kind: kinds.share, which: data.shares[0]?.which ?? 0 };
  }
  function look(one: { kind: number; which: number }) {
    void game.day;
    const key = `${one.kind} ${one.which}`;
    followAsset(key, async () => ({ key, asset: LINED.has(one.kind) ? await ask("asset", one) : null }));
  }
  const shade = (value: number) => (value > 0.05 ? "positive" : value < -0.05 ? "critical" : "muted");
  const percent = (value: number) => `${f.signed(value)}%`;
  function why(kind: number, asset: AssetDetails | null | undefined): string {
    if (asset?.company)
      return fill(m.why, {
        profit: f.money(asset.company.profit, asset.coin ?? "USD"),
        risk: riskWord(asset.company.risk),
      });
    if (kind === kinds.coin) return m.whyCoin;
    if (kind === kinds.property) return m.whyProperty;
    return kind === kinds.good || kind === kinds.money ? m.whyGood : m.whyBond;
  }
  const lineOf = (asset: AssetDetails) =>
    span === "0" ? asset.days : span === "1" ? asset.months.slice(-13) : asset.months;
  const ownedOf = (data: MarketDetails, one: { kind: number; which: number }) =>
    data.wealth?.positions.find((other) => other.kind === one.kind && other.which === one.which);
</script>

<CountryView question="market">
  {#snippet children(data)}
    {const one = $derived(chosen ?? first(data))}
    {const key = $derived(`${one.kind} ${one.which}`)}
    {const asset = $derived(detail?.key === key ? detail.asset : null)}
    {const wealth = $derived(data.wealth)}
    {const owned = $derived(ownedOf(data, one))}
    {const money = $derived(((wealth?.savings ?? 0) * part) / 100)}
    {const mix = $derived(shares(wealth?.positions ?? []))}
    <Board>
      <ScreenTitle title={m.title} sub={fill(m.sub, { place: game.name(data.place) })}>
        <Figures>
          <Figure
            label={fill(m.index, { place: game.name(data.place) })}
            value={f.number(data.index.now)}
            change={percent(data.index.day)}
            changeTone={shade(data.index.day)}
          />
          {#if data.coin !== "USD"}<Figure
              label={m.dollar}
              value={f.money(data.dollar.value, data.coin, 2)}
              change={data.dollar.change === null ? undefined : percent(data.dollar.change)}
            />{/if}
          <Figure label={m.long} value={f.percent(data.long, 1)} />
          <Figure label={m.risk} value={f.number(data.risk)} />
        </Figures>
        <CountryPicker />
      </ScreenTitle>
      <div class="top">
        <Card>
          <div class="hidden-text" {@attach () => look(one)}></div>
          <CardTitle title={assetName(one.kind, one.which, asset?.company ?? owned?.of)}>
            {#if asset}
              <Chips
                label={m.price}
                options={m.spans.map((text, at) => ({ value: String(at), text, label: text }))}
                value={span}
                onchange={(value) => (span = value)}
              />
            {/if}
          </CardTitle>
          {#if asset}
            {const line = $derived(lineOf(asset))}
            {const values = $derived(line.length > 1 ? line : [asset.now, asset.now])}
            {const marks = $derived(axis(values, 3))}
            {const coin = $derived(one.kind === kinds.share ? (asset.coin ?? data.coin) : one.kind > 4 ? "USD" : null)}
            <span class="price">
              <strong class="t-title numbers">{coin ? f.money(asset.now, coin, 2) : f.number(asset.now, 2)}</strong>
              <span class="t-base numbers" style:color={tone(shade(asset.day))}>
                {fill(m.today, { value: percent(asset.day) })}
              </span>
            </span>
            <LineChart
              label={m.price}
              series={[{ values, tone: values.at(-1)! >= values[0]! ? "positive" : "critical" }]}
              min={marks.min}
              max={marks.max}
              ticks={marks.ticks}
              labels={[m.spans[Number(span)]!, i18n.m.time.today]}
              format={(value) => f.compact(value, digits(marks.ticks))}
              height={210}
            />
          {/if}
          <p class="t-base body">{why(one.kind, asset)}</p>
          {#if owned}<p class="t-base">{fill(m.owned, { money: f.money(owned.value, wealth!.coin) })}</p>{/if}
          {#if wealth && !wealth.blind}
            <div class="trade">
              <Slider
                label={m.savings}
                value={part}
                min={1}
                text={fill(m.amount, { money: f.money(money, wealth.coin) })}
                oninput={(value) => (part = value)}
              />
              <Button
                disabled={!owned}
                busy={horizon.busy}
                onclick={() => horizon.venture({ venture: "sell", ...one, part: 1000 }, m.sold)}
              >
                {m.sell}
              </Button>
              <Button
                variant="primary"
                disabled={money < 1}
                busy={horizon.busy}
                onclick={() => horizon.venture({ venture: "buy", ...one, money }, m.bought)}
              >
                {m.buy}
              </Button>
            </div>
            {#if !data.home}<p class="t-detail muted">{m.notHome}</p>{/if}
          {/if}
        </Card>
        {#if wealth}
          <Card>
            <CardTitle title={m.portfolio} note={f.money(wealth.worth, wealth.coin)} />
            {#if mix.length}
              {const before = $derived(wealth.past.at(-13) ?? wealth.past[0] ?? wealth.worth)}
              <div class="mix">
                <Ring
                  label={m.portfolio}
                  parts={mix.map((part) => ({ value: part.share, tone: part.tone, label: part.label }))}
                  size={170}
                  title={before ? percent(((wealth.worth - before) * 100) / before) : undefined}
                  sub={m.year}
                />
                <Legend
                  items={mix.map((part) => ({ label: `${part.label} ${f.percent(part.share)}`, tone: part.tone }))}
                />
              </div>
              <Table
                label={m.portfolio}
                rows={wealth.positions}
                id={(row) => `${row.kind} ${row.which}`}
                onopen={(row) => (chosen = { kind: row.kind, which: row.which })}
                columns={[
                  { key: "asset", label: m.asset, width: 56, text: (row) => assetName(row.kind, row.which, row.of) },
                  {
                    key: "value",
                    label: m.value,
                    width: 44,
                    align: "right",
                    text: (row) => f.money(row.value, wealth.coin),
                    tone: (row) => (row.value >= row.paid ? "positive" : "critical"),
                  },
                ]}
              />
            {:else}<p class="t-base muted">{m.empty}</p>{/if}
            <Figure size="small" label={m.savings} value={f.money(wealth.savings, wealth.coin)} />
            {#if data.governs && !wealth.blind}
              <DecisionCard title={m.office} text={m.officeText}>
                {#snippet actions()}
                  <Button
                    busy={horizon.busy}
                    onclick={() => horizon.venture({ venture: "blind", on: true }, m.blindOn)}
                  >
                    {m.blind}
                  </Button>
                {/snippet}
              </DecisionCard>
            {:else if wealth.blind}
              <p class="t-base body">{m.blindOn}</p>
              <div>
                <Button busy={horizon.busy} onclick={() => horizon.venture({ venture: "blind", on: false })}>
                  {m.unblind}
                </Button>
              </div>
            {/if}
          </Card>
        {/if}
      </div>
      <div class="four">
        <Card>
          <CardTitle title={m.shares} />
          <Table
            label={m.shares}
            rows={data.shares}
            id={(row) => String(row.which)}
            rowHeight={40}
            onopen={(row) => (chosen = { kind: kinds.share, which: row.which })}
            columns={[
              { key: "paper", label: m.paper, width: 46, text: (row) => companyName(row.company) },
              {
                key: "price",
                label: m.price,
                width: 32,
                align: "right",
                text: (row) => f.money(row.now, data.coin, 2),
              },
              {
                key: "day",
                label: m.day,
                width: 22,
                align: "right",
                text: (row) => percent(row.day),
                tone: (row) => shade(row.day),
              },
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={m.bonds} />
          <Table
            label={m.bonds}
            rows={[
              ...data.bonds.map((bond) => ({ kind: bond.kind, which: 0, yield: bond.yield })),
              ...data.funds.map((fund) => ({ kind: kinds.fund as number, which: fund.which, yield: fund.yield })),
              { kind: kinds.property as number, which: 0, yield: data.property.year },
            ]}
            id={(row) => `${row.kind} ${row.which}`}
            rowHeight={40}
            onopen={(row) => (chosen = { kind: row.kind, which: row.which })}
            columns={[
              { key: "asset", label: m.asset, width: 54, text: (row) => assetName(row.kind, row.which) },
              {
                key: "yield",
                label: m.returns,
                width: 46,
                align: "right",
                text: (row) => percent(row.yield),
                tone: (row) => shade(row.yield),
              },
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={m.goods} />
          <Table
            label={m.goods}
            rows={data.goods}
            id={(row) => String(row.which)}
            rowHeight={40}
            onopen={(row) => (chosen = { kind: kinds.good, which: row.which })}
            columns={[
              { key: "good", label: m.good, width: 44, text: (row) => told(horizon.rules?.markets.goods[row.which]) },
              { key: "price", label: m.price, width: 34, align: "right", text: (row) => f.money(row.now, "USD", 2) },
              {
                key: "day",
                label: m.day,
                width: 22,
                align: "right",
                text: (row) => percent(row.day),
                tone: (row) => shade(row.day),
              },
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={m.coins} />
          <Table
            label={m.coins}
            rows={[
              ...data.coins.map((coin) => ({
                kind: kinds.coin as number,
                which: coin.which,
                name: assetName(kinds.coin, coin.which),
                text: f.money(coin.now, "USD", 2),
              })),
              ...data.money.map((other) => ({
                kind: kinds.money as number,
                which: other.which,
                name: other.code,
                text: f.money(other.value, data.coin, other.value < 1 ? 4 : 2),
              })),
            ]}
            id={(row) => `${row.kind} ${row.which}`}
            rowHeight={40}
            onopen={(row) => (chosen = { kind: row.kind, which: row.which })}
            columns={[
              { key: "coin", label: m.coin, width: 46, text: (row) => row.name },
              { key: "value", label: m.value, width: 54, align: "right", text: (row) => row.text },
            ]}
          />
        </Card>
      </div>
    </Board>
  {/snippet}
</CountryView>

<style>
  .top {
    display: grid;
    grid-template-columns: minmax(0, 63fr) minmax(0, 37fr);
    gap: var(--gap-cards);
  }

  .four {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(270px, 1fr));
    gap: var(--gap-cards);
  }

  .price {
    display: flex;
    align-items: baseline;
    gap: var(--space-10);
  }

  .trade {
    margin-top: auto;
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    align-items: end;
    gap: var(--space-12);
  }

  .mix {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-20);
  }

  @media (max-width: 1200px) {
    .top {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
