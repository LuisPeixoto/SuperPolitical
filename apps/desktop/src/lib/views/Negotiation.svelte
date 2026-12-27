<script lang="ts" module>
  /** The points of what is in the proposal, for who gives it. */
  function weight(table: TableDetails, giver: number): number {
    return table.clauses
      .filter((one) => one.giver === giver && one.on)
      .reduce((sum, one) => sum + Math.abs(one.points), 0);
  }
</script>

<script lang="ts">
  import { likely } from "../world/likely.svelte.ts";
  import type { NegotiationDetails, TableDetails } from "../engine/affairs.ts";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";

  import Tag from "../ui/Tag.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { clauseOf, goalOf, levelTone, noteOf, said, treatyOf } from "../world/affairs.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { story } from "../world/news.ts";
  import { portrait } from "../world/text.ts";

  /** A table with two sides: what each one gives, what it will not give, and the chance of a yes (GEO-03, GEO-06). */
  let { number = null }: { number?: number | null } = $props();
  const m = $derived(i18n.m.affairs.negotiation);
  const f = $derived(format());
  let data = $state.raw<NegotiationDetails | null>(null);
  let kind = $state("1");
  const followAll = follow<NegotiationDetails>((found) => (data = found));
  $effect(() => {
    void [game.month, power.changed];
    const asked = { country: game.subject, number };
    followAll(JSON.stringify(asked), () => ask("negotiation", asked));
  });
  const mine = $derived(data !== null && world.governs(data.place.id));
  const label = (id: number) => game.info?.countries[id]?.label ?? [0, 0];
  const lineWords = (numbers: number[]) => numbers.map((one) => said(clauseOf(one)));
  const partTones: Tone[] = ["positive", "party-1", "critical", "warning"];
  const year = (day: number) => f.monthShort(asDate(day));
</script>

{#if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data.table}
  <div class="alone">
    <EmptyState main title={m.empty} text={mine ? m.emptyText : i18n.m.affairs.relations.onlyHead} icon="diplomacy">
      <CountryPicker />
    </EmptyState>
    {#if mine}<div class="start">{@render partners(data)}</div>{/if}
  </div>
{:else}
  {const table = $derived(data.table)}
  {const open = $derived(table.state === 0 && mine)}
  <Panel edge="right" width={290} label={game.name(data.place)}>
    {#if data.head}
      <Portrait person={portrait(data.head)} name={data.head.name} shape="photo" size={0} height={210} silent />
      <div>
        <h2 class="t-panel-title">{data.head.name}</h2>
        <p class="t-caption muted">
          {game.name(data.place)}{mine ? `, ${i18n.m.affairs.you.toLocaleLowerCase()}` : ""}
        </p>
      </div>
    {/if}
    <div>
      <KeyValues
        height={32}
        rows={[
          { label: m.power, value: f.number(data.power, 1) },
          { label: m.word, value: f.number(data.word), tone: levelTone(data.word) },
          { label: m.support, value: f.percent(data.support), tone: levelTone(data.support) },
        ]}
      />
    </div>
    {@render lines(table.lines[1])}
    <div class="team">
      <strong class="t-row">{m.atTable}</strong>
      {#if data.minister}
        <PersonRow person={portrait(data.minister.person)} name={data.minister.person.name} role={m.foreign} />
      {/if}
      {#if data.treasurer}
        <PersonRow person={portrait(data.treasurer.person)} name={data.treasurer.person.name} role={m.finance} />
      {/if}
    </div>
  </Panel>
  <div class="middle">
    <div class="stage">
      <WorldMap
        label={fill(m.title, { kind: said(treatyOf(table.kind)) })}
        mine={data.place.id}
        selected={{ kind: "country", id: table.with.id }}
        arcs={[
          {
            from: label(data.place.id),
            to: label(table.with.id),
            tone: "you",
            weight: 0.4,
            label: game.name(table.with),
          },
        ]}
      />
      <div class="title">
        <Panel kind="float">
          <h1 class="t-title">{fill(m.title, { kind: said(treatyOf(table.kind)).toLocaleLowerCase() })}</h1>
          <span class="t-caption muted">
            {fill(m.sub, {
              one: game.name(data.place),
              other: game.name(table.with),
              round: Math.min(3, table.round),
            })}
          </span>
        </Panel>
      </div>
      <div class="trade">
        <Panel kind="float">
          <span class="t-caption muted">{m.trade}</span>
          <strong class="t-card-title">{fill(m.aYear, { value: f.money(table.trade, "USD") })}</strong>
        </Panel>
      </div>
    </div>
    <div class="desk">
      <div class="offers">
        {#each [0, 1] as giver (giver)}
          <section>
            <CardTitle
              title={fill(m.offers, { place: game.name(giver === 0 ? data.place : table.with) })}
              note={fill(m.weight, { value: weight(table, giver) })}
            />
            <ul>
              {#each table.clauses.filter((one) => one.giver === giver) as one (one.clause)}
                {const clause = $derived(clauseOf(one.clause))}
                <li>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={one.on}
                    disabled={!open || world.busy}
                    onclick={() =>
                      world.deal({ world: "clause", table: table.number, clause: one.clause, giver, on: !one.on })}
                  >
                    <span class={["dot", { on: one.on }]}></span>
                    <span class="words">
                      <span class="t-row">{said(clause)}</span>
                      <span class="t-caption muted">{noteOf(clause)}</span>
                    </span>
                    <strong class="t-row" style:color={tone(one.points >= 0 ? "positive" : "critical")}>
                      {f.signed(one.points, 0)}
                    </strong>
                  </button>
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      </div>
      <section>
        <CardTitle title={fill(m.who, { place: game.name(data.place) })} small />
        <div class="sectors">
          {#each table.sectors.slice(0, 5) as [id, value] (id)}
            <div style:border-color={tone(value > 0 ? "positive" : "critical")}>
              <strong class="t-row">{m.sectors[id] ?? id}</strong>
              <span class="t-detail" style:color={tone(value > 0 ? "positive" : "critical")}>
                {fill(value > 0 ? m.gains : m.loses, { value: Math.abs(value) })}
              </span>
            </div>
          {/each}
        </div>
      </section>
      <Card>
        <div class="chance">
          <div class="number">
            <span class="t-caption muted">{m.chance}</span>
            <strong class="t-display">{likely(table.chance)}</strong>
            <span class="t-caption muted">{fill(m.doubt, { value: table.doubt })}</span>
          </div>
          <div class="parts">
            {#each table.parts as value, at (at)}
              <Meter
                small
                label={m.parts[at]!}
                value={Math.min(100, Math.abs(value) * 2)}
                text={f.signed(value, 0)}
                tone={value < 0 ? "critical" : partTones[at]}
              />
            {/each}
          </div>
          <div class="buttons">
            {#if open}
              <Button
                variant="primary"
                busy={world.busy}
                onclick={() => world.deal({ world: "offer", table: table.number }, m.result)}
              >
                {m.offer}
              </Button>
              <Button busy={world.busy} onclick={() => world.deal({ world: "more", table: table.number }, m.asked)}>
                {m.more}
              </Button>
              <Button busy={world.busy} onclick={() => world.deal({ world: "leave", table: table.number }, m.left)}>
                {m.leave}
              </Button>
            {:else}
              <Tag text={table.state === 1 ? m.signed : m.over} tone={table.state === 1 ? "positive" : "critical"} />
            {/if}
          </div>
        </div>
      </Card>
      <Timeline
        label={i18n.m.affairs.relations.past}
        moments={[
          ...data.past.map((event) => {
            const { title, tone } = story(event);
            return { when: year(event.day), title, tone };
          }),
          {
            when: m.today,
            title: fill(m.title, { kind: said(treatyOf(table.kind)).toLocaleLowerCase() }),
            tone: "you",
          },
        ]}
      />
      {#if mine && (table.state !== 0 || data.tables.length > 1)}
        <div class="more">
          {#if data.tables.length > 1}
            <section>
              <CardTitle title={m.others} small />
              <Rows items={data.tables.filter((one) => one.number !== table.number)} label={m.others} tall>
                {#snippet row(one)}
                  <ItemRow
                    title={`${said(treatyOf(one.kind))}: ${game.name(one.with)}`}
                    tag={one.state === 0 ? undefined : one.state === 1 ? m.signed : m.over}
                    tone={one.state === 1 ? "positive" : "muted"}
                  >
                    <Button size="small" href="#/negotiation/{one.number}">{i18n.m.power.open}</Button>
                  </ItemRow>
                {/snippet}
              </Rows>
            </section>
          {/if}
          {#if table.state !== 0}<section>{@render partners(data)}</section>{/if}
        </div>
      {/if}
    </div>
  </div>
  <Panel width={290} label={game.name(table.with)}>
    {#if table.head}
      <Portrait person={portrait(table.head)} name={table.head.name} shape="photo" size={0} height={210} silent />
      <div>
        <h2 class="t-panel-title">{table.head.name}</h2>
        <p class="t-caption muted">{game.name(table.with)}</p>
      </div>
    {/if}
    <div>
      <KeyValues
        height={32}
        rows={[
          {
            label: m.patience,
            value: m.patiences[table.patience < 35 ? 0 : table.patience < 65 ? 1 : 2]!,
            tone: levelTone(table.patience),
          },
          { label: m.goal, value: goalOf(table.goals[0]) },
          { label: m.bond, value: fill(i18n.m.affairs.conflicts.of, { value: f.number(table.trust) }) },
        ]}
      />
    </div>
    {@render lines(table.lines[0])}
    <div class="team">
      <strong class="t-row">{m.atTable}</strong>
      {#if table.minister}
        <PersonRow person={portrait(table.minister.person)} name={table.minister.person.name} role={m.foreign} />
      {/if}
      {#if data.ambassador}
        <PersonRow
          person={portrait(data.ambassador.person)}
          name={data.ambassador.person.name}
          role={`${m.ambassador}, ${game.name(data.place)}`}
          state={f.number(data.ambassador.grip)}
          tone={levelTone(data.ambassador.grip)}
        />
      {/if}
    </div>
  </Panel>
{/if}

{#snippet lines(numbers: number[])}
  <div class="lines">
    <strong class="t-row">{m.never}</strong>
    {#each lineWords(numbers) as text (text)}<p class="t-detail"><span class="red"></span>{text}</p>{/each}
  </div>
{/snippet}

{#snippet partners(all: NegotiationDetails)}
  <CardTitle title={m.withWhom} />
  <Chips
    label={m.kind}
    options={(world.rules?.treaties ?? []).map((one) => ({ value: String(one.number), label: said(one) }))}
    value={kind}
    onchange={(value) => (kind = value)}
  />
  <Rows items={all.partners.slice(0, 8)} label={m.withWhom} tall>
    {#snippet row(one)}
      <ItemRow
        title={game.name(one.place)}
        text={one.has.includes(Number(kind))
          ? m.has
          : fill(m.wants, { goal: goalOf(one.goal).toLocaleLowerCase(i18n.language) })}
        tag={f.number(one.trust)}
        tone={levelTone(one.trust)}
      >
        <Button
          size="small"
          disabled={one.has.includes(Number(kind))}
          busy={world.busy}
          onclick={async () => {
            if (await world.deal({ world: "table", country: one.place.id, kind: Number(kind) }, m.opened))
              location.hash = "/negotiation";
          }}
        >
          {m.open}
        </Button>
      </ItemRow>
    {/snippet}
  </Rows>
{/snippet}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
    overflow-y: auto;
  }

  .start {
    max-width: 640px;
    margin: var(--space-26) auto 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  .middle {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1 1 200px;
    min-height: 200px;
  }

  .title,
  .trade {
    position: absolute;
  }

  .title {
    left: 20px;
    top: 18px;
  }

  .trade {
    right: 20px;
    bottom: 16px;
  }

  .trade :global(.float) {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .desk {
    flex: 0 1 auto;
    min-height: 0;
    overflow-y: auto;
    padding: var(--space-16) var(--space-20);
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    border-top: 1px solid var(--line);
  }

  .desk > :global(*) {
    flex-shrink: 0;
  }

  .offers,
  .more {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-26);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    min-width: 0;
  }

  li {
    border-top: 1px solid var(--line);
  }

  li button {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--space-12);
    padding: var(--space-8) 0;
    border: 0;
    background: none;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }

  li button:disabled {
    cursor: default;
  }

  .dot {
    flex: none;
    width: 18px;
    height: 18px;
    border: 2px solid var(--muted);
    border-radius: var(--radius-pill);
  }

  .dot.on {
    background: var(--ink);
    border-color: var(--ink);
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .sectors {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: var(--space-10);
  }

  .sectors > div {
    border-top: 3px solid;
    padding-top: var(--space-8);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .chance {
    display: flex;
    align-items: center;
    gap: var(--space-20);
  }

  .number {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .parts {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-12) var(--space-18);
  }

  .buttons {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .lines {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .lines p {
    display: flex;
    align-items: center;
    gap: var(--space-10);
  }

  .red {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: var(--radius-pill);
    background: var(--critical);
  }

  .team {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }
</style>
