<script lang="ts">
  import { likely } from "../world/likely.svelte.ts";
  import BarChart from "../charts/BarChart.svelte";
  import type { ConflictDetails } from "../engine/affairs.ts";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ChoiceCard from "../ui/ChoiceCard.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import Rows from "../ui/Rows.svelte";
  import SegmentedBar from "../ui/SegmentedBar.svelte";
  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import { blocName, conflictOf, levelTone, motionOf, noteOf, said, versus, where } from "../world/affairs.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { date, people } from "../world/text.ts";

  /** A conflict from close. A side gives one order for each region, and the first numbers are always people (DEF-04, DEF-05, DEF-06). */
  let { number = null }: { number?: number | null } = $props();
  const m = $derived(i18n.m.affairs.conflict);
  const f = $derived(format());
  let data = $state.raw<ConflictDetails | null>(null);
  let region = $state<number | null>(null);
  let order = $state<number | null>(null);
  let declaring = $state(false);
  const followAll = follow<ConflictDetails>((found) => (data = found));
  $effect(() => {
    void [game.month, power.changed];
    const asked = { country: game.subject, number };
    followAll(JSON.stringify(asked), () => ask("conflict", asked));
  });
  type Found = NonNullable<ConflictDetails["conflict"]>;
  /** The side of the player is orange, and the other one is red. Who only watches sees blue and red. */
  const sideTone = (one: Found, side: number): Tone =>
    one.mine === side ? "you" : one.mine === null && side === 0 ? "party-1" : "critical";
  const sideName = (one: Found, side: number) => (one.sides[side] ? game.name(one.sides[side]) : m.group);
  function status(one: Found): string {
    const kind = said(conflictOf(one.kind));
    if (one.phase === 2) return fill(m.over, { kind, date: date(one.ended ?? one.since) });
    if (one.phase === 1) return fill(m.truce, { kind, date: date(one.until ?? one.since) });
    return fill(m.day, { kind, day: f.number((game.day ?? one.since) - one.since + 1) });
  }
  const held = (one: Found) =>
    new Map<number, Tone>(one.fronts.map((front) => [front.region.id, sideTone(one, front.held >= 50 ? 0 : 1)]));
  const theater = (one: Found) => [
    { label: m.engaged, of: (side: number) => people(one.people[side]!) },
    { label: m.strength, of: (side: number) => f.percent(one.strength[side]!) },
    { label: m.morale, of: (side: number) => f.percent(one.support[side]!) },
    {
      label: m.readiness,
      of: (side: number) => {
        const force = one.forces[side];
        return force ? f.percent(force.ready.reduce((a, b) => a + b, 0) / 3) : i18n.m.world.noData;
      },
    },
    { label: m.lost, of: (side: number) => f.number(one.deadOf[side]!) },
    {
      label: m.cost,
      of: (side: number) => (one.cost[side] === null ? i18n.m.world.noData : f.money(one.cost[side]!, "USD")),
    },
  ];
  type Line = ReturnType<typeof theater>[number];
</script>

{#if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data.conflict}
  <div class="alone">
    <EmptyState main title={m.none} text={m.noneText} icon="defense"><CountryPicker /></EmptyState>
  </div>
{:else}
  {const one = $derived(data.conflict)}
  {const mine = $derived(one.mine !== null && one.phase !== 2 && world.governs(data.place.id))}
  {const front = $derived(one.fronts.find((line) => line.region.id === region) ?? one.fronts[0])}
  {const now = $derived(front && one.mine !== null ? front.orders[one.mine]! : null)}
  <div class="stage">
    <WorldMap
      label={versus(one)}
      only={one.place.id}
      held={held(one)}
      selected={front ? { kind: "region", id: front.region.id } : { kind: "country", id: one.place.id }}
      focus={{ kind: "country", id: one.place.id }}
      onpick={(place) => {
        const id = place.kind === "region" ? place.id : null;
        if (id !== null && one.fronts.some((line) => line.region.id === id)) region = id;
      }}
    />
    <div class="title">
      <Panel kind="float">
        <span class="t-caption critical">{status(one)}</span>
        <h1 class="t-title">{versus(one)}</h1>
        <span class="t-caption muted">{where(one)}</span>
      </Panel>
    </div>
    <div class="legend">
      <Panel kind="float">
        <Legend items={[0, 1].map((side) => ({ label: sideName(one, side), tone: sideTone(one, side) }))} />
      </Panel>
    </div>
    {#if one.fronts.length}
      <div class="control">
        <Panel kind="float" width={250}>
          <span class="t-caption muted">{m.control}</span>
          <SegmentedBar
            label={m.control}
            parts={[
              { value: one.held, tone: sideTone(one, 0), label: sideName(one, 0) },
              { value: 100 - one.held, tone: sideTone(one, 1), label: sideName(one, 1) },
            ]}
          />
          <p class="ends t-caption">
            <span>{sideName(one, 0)} {f.percent(one.held)}</span><span>
              {sideName(one, 1)}
              {f.percent(100 - one.held)}
            </span>
          </p>
        </Panel>
      </div>
    {/if}
  </div>
  <Panel width={620} label={versus(one)}>
    <div class="figures">
      <Figure label={m.dead} value={people(one.dead)} valueTone="critical" />
      <Figure label={m.refugees} value={people(one.refugees)} valueTone="warning" />
      <Figure label={m.destroyed} value={f.money(one.ruined, "USD")} />
      {#if one.daily !== null}<Figure label={m.daily} value={f.money(one.daily, one.coin)} valueTone="warning" />{/if}
      <Figure
        label={m.support}
        value={f.percent(one.support[one.mine ?? 0]!)}
        valueTone={levelTone(one.support[one.mine ?? 0]!)}
      />
    </div>
    <p class="t-detail body">{people(one.deadOf[2])} {m.civil}.</p>
    {#if one.phase === 2}
      <p class="t-base">
        {fill(m.outcomes[one.outcome]!, { first: sideName(one, 0), second: sideName(one, 1) })}
      </p>
    {:else if !one.fronts.length}<p class="t-detail muted">{m.noFronts}</p>
    {:else if mine && front}
      <CardTitle title={`${m.orders}: ${front.region.name}`} note={m.ordersNote} />
      {#if one.fronts.length > 1}
        <Select
          label={m.region}
          hideLabel
          options={one.fronts.map((line) => ({ value: String(line.region.id), label: line.region.name }))}
          value={String(front.region.id)}
          onchange={(value) => (region = Number(value))}
        />
      {/if}
      <div class="orders">
        {#each world.rules?.orders ?? [] as rule, at (rule.id)}
          <ChoiceCard
            title={said(rule)}
            text={noteOf(rule)}
            effect={`${fill(m.odds, { value: f.percent(front.odds[at]!) })}. ${m.losses[at]}`}
            tone={at === 1 ? "critical" : "positive"}
            selected={(order ?? now) === at}
            onclick={() => (order = at)}
          />
        {/each}
      </div>
    {:else}
      <CardTitle title={m.fronts} />
      <Rows items={one.fronts} label={m.fronts} padding={8} tall>
        {#snippet row(line)}
          <ItemRow
            title={line.region.name}
            text={`${f.number(line.dead)} ${m.dead.toLocaleLowerCase()}, ${people(line.moved)} ${m.moved}`}
            tag={fill(m.held, {
              side: sideName(one, line.held >= 50 ? 0 : 1),
              value: f.percent(Math.max(line.held, 100 - line.held)),
            })}
            tone={sideTone(one, line.held >= 50 ? 0 : 1)}
          />
        {/snippet}
      </Rows>
    {/if}
    <CardTitle title={m.theater} />
    <Table
      label={m.theater}
      rows={theater(one)}
      id={(row: Line) => row.label}
      columns={[
        { key: "label", label: m.side, width: 40, text: (row: Line) => row.label },
        { key: "first", label: sideName(one, 0), width: 30, align: "right", text: (row: Line) => row.of(0) },
        { key: "second", label: sideName(one, 1), width: 30, align: "right", text: (row: Line) => row.of(1) },
      ]}
    />
    {#if one.past.length > 2}
      <CardTitle title={m.past} small />
      <BarChart
        label={m.past}
        height={96}
        bars={[...one.past]
          .slice(0, 12)
          .reverse()
          .map((value, at, all) => ({
            name: f.monthShort(asDate((game.day ?? 0) - (all.length - 1 - at) * 30)).split(" ")[0]!,
            value,
            text: people(value),
            tone: "critical",
          }))}
      />
    {/if}
    {#if one.phase !== 2}
      <CardTitle title={m.path}>
        {#if one.mediator}<Tag text={fill(m.mediation, { place: game.name(one.mediator) })} tone="party-1" />{/if}
      </CardTitle>
      <ItemRow title={m.talks} tag={f.percent(one.talks)} tone={levelTone(one.talks)} />
      {#each one.votes.filter((line) => line.open) as vote (vote.number)}
        <ItemRow title={said(motionOf(vote.kind))} text={blocName(vote.bloc)} tag={m.votes} tone="party-1" />
      {/each}
      {#if mine && one.ways}
        {#if one.ways.truce !== null}
          <ItemRow title={m.ceasefire} text={m.ceasefireText} tag={f.percent(one.ways.truce)} tone="warning">
            <Button
              size="small"
              busy={world.busy}
              onclick={() => world.deal({ world: "truce", conflict: one.number }, m.tried)}
            >
              {i18n.m.affairs.relations.sure}
            </Button>
          </ItemRow>
        {/if}
        {#each one.ways.peace as chance, terms (terms)}
          {#if one.fronts.length || terms === 1}<ItemRow
              title={m.terms[terms]!}
              text={m.termsText[terms]}
              tag={likely(chance)}
              tone={levelTone(chance)}
            >
              <Button
                size="small"
                busy={world.busy}
                onclick={() => world.deal({ world: "peace", conflict: one.number, terms }, m.tried)}
              >
                {i18n.m.affairs.relations.sure}
              </Button>
            </ItemRow>{/if}
        {/each}
      {/if}
    {/if}
    {#if mine}
      <div class="acts">
        {#if front}
          <Button
            variant="primary"
            disabled={order === null || order === now}
            busy={world.busy}
            onclick={async () => {
              const done = await world.deal(
                { world: "order", conflict: one.number, region: front.region.id, order: order ?? 0 },
                m.given,
              );
              if (done) order = null;
            }}
          >
            {m.give}
          </Button>
        {/if}
        {#if one.kind !== 1 && one.force === 1}
          <Button variant="danger" onclick={() => (declaring = true)}>{m.war}</Button>
        {/if}
      </div>
    {:else if one.phase !== 2}<p class="t-detail muted">{m.watch}</p>{/if}
    {const others = $derived((data.others ?? []).filter((line) => line.number !== one.number))}
    {#if others.length}
      <CardTitle title={m.others} small />
      <Rows items={others.slice(0, 6)} label={m.others} padding={6} tall>
        {#snippet row(line)}
          <ItemRow
            title={versus(line)}
            text={`${said(conflictOf(line.kind))}, ${people(line.dead)} ${m.dead.toLocaleLowerCase()}`}
          >
            <Button size="small" href="#/conflict/{line.number}">{i18n.m.power.open}</Button>
          </ItemRow>
        {/snippet}
      </Rows>
    {/if}
  </Panel>
  <Dialog open={declaring} title={m.war} onclose={() => (declaring = false)}>
    <p class="t-base body">{i18n.m.affairs.conflicts.declareText}</p>
    {#snippet actions()}
      <Button onclick={() => (declaring = false)}>{i18n.m.affairs.relations.keep}</Button>
      <Button
        variant="danger"
        busy={world.busy}
        onclick={async () => {
          if (await world.deal({ world: "war", dispute: one.dispute }, m.given)) declaring = false;
        }}
      >
        {m.war}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .stage {
    position: relative;
    flex: 1;
    min-width: 0;
  }

  .title,
  .legend,
  .control {
    position: absolute;
  }

  .title {
    left: 20px;
    top: 18px;
    max-width: 420px;
  }

  .title :global(.float),
  .control :global(.float) {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .critical {
    color: var(--critical);
  }

  .legend {
    left: 20px;
    bottom: 16px;
  }

  .control {
    right: 20px;
    bottom: 16px;
  }

  .ends {
    display: flex;
    justify-content: space-between;
    gap: var(--space-10);
  }

  .figures {
    display: flex;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-14);
  }

  .orders {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-10);
  }

  .acts {
    display: flex;
    gap: var(--space-8);
  }

  @media (max-width: 1500px) {
    .control {
      display: none;
    }
  }
</style>
