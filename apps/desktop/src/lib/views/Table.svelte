<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import type { SupplyInfo } from "../engine/supply.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { provide } from "../stores/supply.ts";
  import Bar from "../ui/Bar.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";

  /** What people buy every day: who keeps each part of the price, what pushed it, and what can be done. */
  const m = $derived(i18n.m.supply);
  const f = $derived(format());
  let data = $state.raw<SupplyInfo | null>(null);
  let known = $state(false);
  let chosen = $state(0);
  $effect(() => {
    void [game.month, circle.changed];
    void ask("supply", { country: game.subject }).then((found) => ([data, known] = [found, true]));
  });
  const chain = $derived(data?.chains[chosen]);
  const kept = $derived(chain ? chain.links.map((link) => link.margin) : []);
  // What the four links do not keep pays what is inside: seeds, fuel, wages and tax.
  const inside = $derived(Math.max(0, 100 - kept.reduce((sum, one) => sum + one, 0)));
  const past = $derived(chain && chain.past.length > 1 ? chain.past : [100, 100]);
  const o = $derived(i18n.m.public.own);
  /** The number of the State among the owners. */
  const STATE = 2;
  const own = (link: number, how: number) => provide({ supply: "own", chain: chosen, link, how }, m.done);
  const off = $derived(chain ? chain.price - 100 : 0);
  const ownerTone = (power: number): Tone => (power > 68 ? "critical" : power > 44 ? "warning" : "positive");
  const push = $derived(Math.max(10, ...(chain?.causes.map((one) => Math.abs(one.by)) ?? [])));
</script>

{#if !known}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data || !chain}
  <div class="alone"><EmptyState main title={m.nav.table} text={m.families.none} icon="trade" /></div>
{:else}
  <Board>
    <ScreenTitle
      title={fill(m.title, { what: m.chains[chain.id], price: f.number(chain.price) })}
      sub={Math.abs(off) < 2 ? m.same : fill(off > 0 ? m.dearer : m.cheaper, { value: f.percent(Math.abs(off)) })}
    >
      <CountryPicker />
    </ScreenTitle>
    <div class="tabs" role="tablist" aria-label={m.nav.table}>
      {#each data.chains as one, at (one.id)}
        <button
          type="button"
          role="tab"
          aria-selected={at === chosen}
          onclick={() => (chosen = at)}
          data-chain={one.id}
        >
          <strong class="t-card-title">{m.chains[one.id]}</strong>
          <span
            class="t-base"
            style:color={tone(one.shortage > 12 ? "critical" : one.price > 115 ? "warning" : "positive")}
          >
            {one.shortage > 12 ? fill(m.shortage, { count: one.shortage }) : m.fine}
          </span>
        </button>
      {/each}
    </div>
    <Card>
      <CardTitle title={m.who} note={m.cents} />
      <ol class="links">
        {#each chain.links as link, at (at)}
          <li>
            <span
              class="bar"
              style:height={`${Math.max(8, link.margin * 5)}px`}
              style:background={tone(ownerTone(link.power))}
            >
              <strong class="t-card-title">{f.number(link.margin)}</strong>
            </span>
            <strong class="t-lead">{m.links[chain.id][at]}</strong>
            <span class="t-detail muted">{m.owners[link.owner]}</span>
            {#if data.nation}
              {#if link.owner === STATE}
                <Button size="small" busy={circle.busy} onclick={() => own(at, 0)}>{o.sell}</Button>
                <Button size="small" busy={circle.busy} onclick={() => own(at, 3)}>{o.order}</Button>
                <Button size="small" variant="quiet" busy={circle.busy} onclick={() => own(at, 2)}>{o.friend}</Button>
              {:else}<Button size="small" busy={circle.busy} onclick={() => own(at, 1)}>{o.buy}</Button>{/if}
            {/if}
          </li>
        {/each}
        <li>
          <span class="bar" style:height={`${Math.min(200, inside * 2.4)}px`} style:background={tone("off")}>
            <strong class="t-card-title">{f.number(inside)}</strong>
          </span>
          <strong class="t-lead">{m.causes[5]}</strong>
          <span class="t-detail muted">{m.causes[3]}</span>
        </li>
      </ol>
    </Card>
    <Card>
      <CardTitle title={m.why} />
      {#each chain.causes as one (one.cause)}
        <div class="cause" data-cause={one.cause}>
          <span class="words">
            <strong class="t-lead">{m.causes[one.cause]}</strong><span class="t-detail muted">
              {m.causeText[one.cause]}
            </span>
          </span>
          <Bar value={(Math.abs(one.by) / push) * 100} tone={one.by > 0 ? "critical" : "positive"} />
          <span class="t-lead" style:color={tone(one.by > 0 ? "critical" : "positive")}>{f.signed(one.by)}%</span>
        </div>
      {:else}<p class="t-base muted">{m.whyNone}</p>{/each}
    </Card>
  </Board>
  <Panel width={440} label={m.acts}>
    <strong class="t-panel-title">{f.plural(m.stock, chain.stock)}</strong>
    <p class="t-base">{chain.shortage > 0 ? fill(m.shortage, { count: chain.shortage }) : m.fine}</p>
    {#if chain.since !== null}<Button href={`#/news/${chain.since}`}>{i18n.m.news.why}</Button>{/if}
    <LineChart
      label={m.chart}
      height={150}
      min={Math.max(0, Math.min(...past) - 10)}
      max={Math.max(...past) + 10}
      ticks={[100]}
      labels={[]}
      series={[{ tone: "warning", values: past }]}
    />
    <h2 class="t-card-title-small">{m.profit}</h2>
    <p class="t-base">{fill(m.profitText, { value: `${f.number(chain.purse)}%` })}</p>
    <h2 class="t-card-title-small">{m.acts}</h2>
    {#if !data.nation}<p class="t-base muted">{m.only}</p>{/if}
    {#each m.measures as title, how (how)}
      {const now = $derived(chain.measures.find((one) => one.how === how))}
      <div class="act">
        <span class="words">
          <strong class="t-lead">{title}</strong><span class="t-detail muted">{m.measureText[how]}</span>
        </span>
        {#if now}<span class="t-detail" style:color={tone("positive")}>{f.plural(m.active, now.months)}</span>
        {:else}
          <Button
            size="small"
            disabled={!data.nation}
            busy={circle.busy}
            title={fill(m.strength, { value: m.costs[how]! })}
            onclick={() => provide({ supply: "measure", chain: chosen, how }, m.done)}
          >
            {fill(m.strength, { value: m.costs[how]! })}
          </Button>
        {/if}
      </div>
    {/each}
  </Panel>
{/if}

<style>
  .alone {
    flex: 1;
    display: grid;
    place-items: center;
  }

  .tabs {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--space-10);
  }

  .tabs button {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-12) var(--space-16);
    text-align: left;
    color: var(--ink);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  .tabs [aria-selected="true"] {
    border-color: var(--you);
    background: var(--raised);
  }

  .links {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    align-items: end;
    gap: var(--space-12);
    min-height: 220px;
  }

  .links li {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-4);
    text-align: center;
  }

  .bar {
    width: 72px;
    min-height: 34px;
    display: grid;
    place-items: start center;
    padding-top: var(--space-6);
    color: var(--bg);
    border-radius: var(--radius-tile) var(--radius-tile) 0 0;
  }

  .cause {
    display: grid;
    grid-template-columns: minmax(240px, 1fr) 1.4fr 80px;
    align-items: center;
    gap: var(--space-20);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  .cause > :last-child {
    text-align: right;
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .act {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: var(--space-12);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  p,
  h2 {
    margin: 0;
  }
</style>
