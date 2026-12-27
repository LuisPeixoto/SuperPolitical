<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { FirmDetails } from "../engine/horizon.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import TextField from "../ui/TextField.svelte";
  import { axis, companyName, digits } from "../world/economy.ts";
  import Figures from "../world/Figures.svelte";
  import { noted, told } from "../world/horizon.ts";
  import { date, portrait } from "../world/text.ts";
  import TownSearch from "../world/TownSearch.svelte";

  /** The company of the player: what it charges, pays and makes, who owns it and where it is (ECO-12, MOD-04). */
  const m = $derived(i18n.m.horizon.firm);
  const f = $derived(format());
  let data = $state.raw<FirmDetails | null>(null);
  let empty = $state(false);
  let name = $state("");
  let sector = $state(5);
  let selling = $state(false);
  let opening = $state(false);
  let dials = $state<Record<number, number>>({});
  const followFirm = follow<FirmDetails>(
    (found) => ([data, empty] = [found, false]),
    () => (empty = true),
  );
  $effect(() => {
    void [game.month, power.changed];
    followFirm("firm", () => ask("firm", {}));
  });
  const money = (value: number) => f.money(value, data?.coin ?? "USD");
  let later: ReturnType<typeof setTimeout> | undefined;
  function dial(which: number, value: number) {
    dials = { ...dials, [which]: value };
    clearTimeout(later);
    later = setTimeout(async () => {
      await horizon.venture({ venture: "dial", which, value });
      dials = {};
    }, 400);
  }
  const change = (now: number, before: number | undefined) =>
    before ? `${f.signed(((now - before) * 100) / Math.abs(before), 0)}%` : undefined;
  const mood = (value: number): 0 | 1 | 2 => (value > 58 ? 2 : value > 34 ? 1 : 0);
  const moods = ["critical", "warning", "positive"] as const;
</script>

{#if empty}
  <div class="alone"><EmptyState main title={m.title} text={i18n.m.person.nobodyText} icon="business" /></div>
{:else if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data.firm}
  <Board>
    <ScreenTitle
      title={m.none}
      sub={fill(m.noneText, { place: data.home.name, money: money(data.cost), savings: money(data.savings) })}
    />
    <div class="form">
      <Card>
        {#if data.governs}<p class="t-base body">{m.governs}</p>{:else}
          <TextField label={m.name} bind:value={name} maxlength={40} />
          <Select
            label={m.sector}
            options={i18n.m.lists.sectors.slice(0, 8).map((label, at) => ({ value: String(at), label }))}
            value={String(sector)}
            onchange={(value) => (sector = Number(value))}
          />
          <Button
            variant="primary"
            disabled={!name.trim() || data.savings < data.cost}
            busy={horizon.busy}
            onclick={() => horizon.venture({ venture: "open", name: name.trim(), sector }, m.opened)}
          >
            {m.open}
          </Button>
        {/if}
      </Card>
    </div>
  </Board>
{:else}
  {const firm = $derived(data.firm)}
  {const lines = $derived(firm.months.length > 1 ? firm.months : [firm.months[0] ?? [0, 0], firm.months[0] ?? [0, 0]])}
  {const marks = $derived(axis([0, ...lines.flat()], 3))}
  <aside>
    <div class="logo"><strong class="t-display-small">{firm.name}</strong></div>
    <div>
      <h2 class="t-title">{firm.name}</h2>
      <p class="t-base muted">{fill(m.founded, { date: date(firm.founded) })}</p>
    </div>
    <KeyValues
      rows={[
        { label: m.own, value: f.percent(firm.own) },
        { label: m.value, value: money(firm.value), tone: "positive" },
        { label: m.staff, value: f.number(firm.staff) },
        { label: m.cash, value: money(firm.cash) },
        { label: m.debt, value: money(firm.debt), tone: firm.debt ? "warning" : "ink" },
        {
          label: m.risk,
          value: f.percent(firm.risk),
          tone: firm.risk > 25 ? "critical" : firm.risk > 10 ? "warning" : "positive",
        },
      ]}
    />
    <CardTitle title={m.partners} />
    {#each firm.partners as one (one.person.id)}
      <div class="partner">
        <PersonRow
          person={portrait(one.person)}
          name={one.person.name}
          role={fill(m.partner, { share: f.percent(one.share), date: date(one.since) })}
          state={m.moods[mood(one.mood)]}
          tone={moods[mood(one.mood)]}
        />
        <Button
          size="small"
          disabled={firm.cash < one.asks}
          busy={horizon.busy}
          onclick={() => horizon.venture({ venture: "buyOut", person: one.person.id }, m.boughtOut)}
        >
          {fill(m.buyOut, { money: money(one.asks) })}
        </Button>
      </div>
    {:else}<p class="t-base muted">{m.noPartners}</p>{/each}
    <div class="actions">
      <Button full onclick={() => (selling = true)}>{m.close}</Button>
      <Button
        variant="primary"
        full
        busy={horizon.busy}
        onclick={() => horizon.venture({ venture: "investor" }, m.invested)}
      >
        {m.investor}
      </Button>
    </div>
  </aside>
  <Board>
    <ScreenTitle
      title={m.title}
      sub={fill(m.sub, {
        sector: i18n.m.lists.sectors[firm.sector]!,
        branches: f.plural(m.branchesOf, firm.branches.length),
        staff: f.number(firm.staff),
      })}
    >
      <Figures>
        {#if firm.month}
          <Figure label={m.sold} value={money(firm.month[0])} change={change(firm.month[0], firm.before?.[0])} />
          <Figure
            label={m.profit}
            value={money(firm.month[1])}
            change={change(firm.month[1], firm.before?.[1])}
            valueTone={firm.month[1] < 0 ? "critical" : undefined}
          />
        {/if}
        <Figure label={m.share} value={f.percent(firm.share, 1)} />
        <Figure label={m.brand} value={fill(m.ofHundred, { value: f.number(firm.brand) })} />
      </Figures>
    </ScreenTitle>
    <div class="top">
      <Card>
        <CardTitle title={m.lines}>
          <Legend
            items={[
              { label: m.line[0]!, tone: "you" },
              { label: m.line[1]!, tone: "undecided" },
            ]}
          />
        </CardTitle>
        <LineChart
          label={m.lines}
          series={[
            { values: lines.map((one) => one[1]), tone: "undecided" },
            { values: lines.map((one) => one[0]), tone: "you" },
          ]}
          min={marks.min}
          max={marks.max}
          ticks={marks.ticks}
          labels={[f.monthShort(asDate(firm.founded)), i18n.m.time.today]}
          format={(value) => f.compact(value, digits(marks.ticks))}
          height={240}
        />
      </Card>
      <Card>
        <CardTitle title={m.decisions} />
        {#each m.dials as label, at (at)}
          {const value = $derived(dials[at] ?? firm.dials[at]!)}
          <Slider
            {label}
            {value}
            min={firm.least[at]}
            max={firm.most[at]}
            step={10}
            text={at === 1 ? money((firm.wage * value) / 1000) : f.percent(value / 10)}
            oninput={(value) => dial(at, value)}
          />
        {/each}
        {#if firm.demand !== null}
          <p class="t-detail body">{fill(m.demand, { value: f.percent(firm.demand) })}</p>
        {/if}
      </Card>
    </div>
    <div class="four">
      <Card>
        <CardTitle title={m.branches} />
        <Table
          label={m.branches}
          rows={firm.branches}
          id={(row) => String(row.place.id)}
          rowHeight={42}
          onopen={(row) => (location.hash = `/city/${row.place.id}`)}
          columns={[
            { key: "place", label: m.branch, width: 46, text: (row) => row.place.name },
            { key: "part", label: m.part, width: 24, align: "right", text: (row) => f.percent(row.share) },
            { key: "people", label: m.people, width: 30, align: "right", text: (row) => f.number(row.staff) },
          ]}
        />
        <div><Button onclick={() => (opening = true)}>{m.newBranch}</Button></div>
      </Card>
      <Card>
        <CardTitle title={m.rivals} />
        {#each firm.rivals as one (one.company.id)}
          <Meter
            small
            label={companyName(one.company)}
            value={one.share}
            text={f.percent(one.share, 1)}
            tone="party-1"
          />
        {/each}
        <Meter small label={firm.name} value={firm.share} text={f.percent(firm.share, 1)} tone="you" />
      </Card>
      <Card>
        <CardTitle title={m.chances} />
        {#each firm.chances as one (one.number)}
          {const rule = $derived(horizon.rules?.markets.chances[one.kind])}
          <div class="chance">
            <ItemRow
              title={`${told(rule)}, ${money(one.value)}`}
              text={`${noted(rule)} ${fill(m.until, { date: date(one.until) })}.`}
              icon={rule?.public ? "government" : "trade"}
              tone={rule?.public && data.serves ? "critical" : "positive"}
            />
            <span class="buttons">
              <Button
                size="small"
                variant="soft"
                busy={horizon.busy}
                onclick={() => horizon.venture({ venture: "chance", number: one.number, take: true }, m.taken)}
              >
                {m.take}
              </Button>
              <Button
                size="small"
                busy={horizon.busy}
                onclick={() => horizon.venture({ venture: "chance", number: one.number, take: false })}
              >
                {m.leave}
              </Button>
            </span>
          </div>
        {:else}<p class="t-base muted">{m.noChances}</p>{/each}
      </Card>
      <Card>
        <CardTitle title={m.money} />
        <Button busy={horizon.busy} onclick={() => horizon.venture({ venture: "grow" }, m.grew)}>{m.grow}</Button>
        {#if firm.limit > 1}
          <Button
            busy={horizon.busy}
            onclick={() => horizon.venture({ venture: "borrow", money: firm.limit / 2 }, m.borrowed)}
          >
            {fill(m.borrow, { money: money(firm.limit / 2) })}
          </Button>
        {/if}
        {#if firm.debt > 0 && firm.cash > 1}
          {const pays = $derived(Math.min(firm.debt, firm.cash) * 0.9)}
          <Button busy={horizon.busy} onclick={() => horizon.venture({ venture: "repay", money: pays }, m.repaid)}>
            {fill(m.repay, { money: money(pays) })}
          </Button>
        {/if}
      </Card>
    </div>
    {#if data.serves}<p class="t-base warn">{m.conflict}</p>{/if}
  </Board>
  <Dialog open={opening} title={m.newBranch} onclose={() => (opening = false)}>
    <p class="t-base body">{fill(m.branchText, { money: money(firm.branchCost) })}</p>
    <TownSearch
      label={i18n.m.newGame.find}
      onpick={async (town) => {
        if (await horizon.venture({ venture: "branch", town: town.id }, m.branched)) opening = false;
      }}
    />
  </Dialog>
  <Dialog open={selling} title={m.close} onclose={() => (selling = false)}>
    <p class="t-base body">{fill(m.closeText, { money: money((firm.value * firm.own) / 100) })}</p>
    {#snippet actions()}
      <Button onclick={() => (selling = false)}>{m.stay}</Button>
      <Button
        variant="danger"
        busy={horizon.busy}
        onclick={async () => {
          if (await horizon.venture({ venture: "close" }, m.closed)) selling = false;
        }}
      >
        {m.close}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .form {
    max-width: 560px;
  }

  aside {
    width: 400px;
    flex: none;
    padding: var(--space-18) var(--space-20);
    border-right: 1px solid var(--line);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  aside > :global(*) {
    flex: none;
  }

  .logo {
    height: 160px;
    border-radius: var(--radius-card);
    background: var(--you);
    color: var(--bg);
    display: grid;
    place-items: center;
    padding: var(--space-14);
    text-align: center;
    overflow: hidden;
  }

  .partner,
  .chance {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-8);
    border-top: 1px solid var(--line);
    padding-top: var(--space-10);
  }

  .partner > :global(:first-child),
  .chance > :global(:first-child) {
    align-self: stretch;
  }

  .actions {
    margin-top: auto;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--space-10);
  }

  .buttons {
    display: flex;
    gap: var(--space-8);
  }

  .top {
    display: grid;
    grid-template-columns: minmax(0, 56fr) minmax(0, 44fr);
    gap: var(--gap-cards);
  }

  .four {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(270px, 1fr));
    gap: var(--gap-cards);
  }

  .warn {
    color: var(--warning);
  }

  @media (max-width: 1500px) {
    aside {
      width: 310px;
    }
  }
</style>
