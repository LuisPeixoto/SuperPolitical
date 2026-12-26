<script lang="ts">
  import type { LadderStep } from "../engine/elections.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { lawName, power } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Figures from "../world/Figures.svelte";
  import Bars from "../world/Bars.svelte";
  import { officeOf } from "../world/news.ts";
  import { date } from "../world/text.ts";

  /** The offices of a life, what each one asks for, and where the player is known (PER-06, PER-07). */
  const m = $derived(i18n.m.votes.career);
  const f = $derived(format());
  const data = $derived(race.career);
  let chosen = $state<number | null>(null);
  let leaving = $state(false);
  const order = [7, 3, 6, 2, 4, 5, 0];
  const year = (day: number) => asDate(day).getUTCFullYear();
  const why = (one: LadderStep) =>
    one.now
      ? m.now
      : one.refused === null
        ? m.may
        : one.refused === "already"
          ? m.running
          : (i18n.m.power.refusals[one.refused as "noParty"] ?? "");
</script>

{#if !data}
  <div class="alone"><EmptyState title={m.title} text={i18n.m.power.refusals.noOffice} icon="character" /></div>
{:else}
  {const steps = $derived(order.map((seat) => data.ladder.find((one) => one.seat === seat)!))}
  {const one = $derived(
    steps.find((step) => step.seat === chosen) ?? steps.find((step) => step.refused === null) ?? steps[0]!,
  )}
  <Board>
    <ScreenTitle title={m.title} sub={m.sub}>
      <Figures>
        <Figure label={m.savings} value={f.compact(data.savings)} />
        <Figure label={m.strength} value={f.number(data.strength)} />
        <Figure label={fill(m.known, { place: data.home.name })} value={f.number(data.town)} />
      </Figures>
    </ScreenTitle>
    <Card>
      <CardTitle title={m.offices} />
      <div class="offices">
        {#each steps as step (step.seat)}
          <button
            type="button"
            class={{ now: step.now, had: step.held?.won && !step.now }}
            aria-pressed={step.seat === one.seat}
            onclick={() => (chosen = step.seat)}
          >
            <strong class="t-row">{officeOf(step.seat, true, data.person.female)}</strong>
            <span class="t-caption">
              {step.now
                ? m.now
                : step.held?.won
                  ? fill(m.won, { year: year(step.held.from) })
                  : step.refused === null
                    ? m.may
                    : f.number(step.known) + " / " + f.number(step.asks)}
            </span>
          </button>
        {/each}
      </div>
      <div class="chosen">
        <div>
          <strong class="t-card-title-small">
            {officeOf(one.seat, true, data.person.female)}, {game.name(one.place)}
          </strong>
          <p class="t-base body">
            {one.vote === null ? "" : `${fill(m.votes, { date: date(one.vote) })}. `}{fill(m.asks, {
              value: f.number(one.asks),
              own: f.number(one.known),
            })}
            {fill(m.least, { value: one.least })}
          </p>
          <p class="t-detail muted">{why(one)}</p>
        </div>
        <Button
          variant="primary"
          disabled={one.refused !== null}
          busy={race.busy}
          onclick={async () => {
            if (await race.step({ do: "run", office: one.id }, m.running)) location.hash = "/campaign";
          }}
        >
          {m.run}
        </Button>
      </div>
    </Card>
    <div class="three">
      <Card>
        <CardTitle title={m.cv} />
        {#if data.held.length}
          <Rows items={data.held.slice(0, 9)} padding={6}>
            {#snippet row(held)}
              <ItemRow
                title={`${officeOf(held.seat, true, data.person.female)}, ${game.name(held.place)}`}
                text={held.won
                  ? `${held.to === null ? fill(m.from, { from: date(held.from) }) : fill(m.fromTo, { from: year(held.from), to: year(held.to) })}${held.votes ? `, ${fill(m.withVotes, { votes: f.number(held.votes) })}` : ""}`
                  : fill(m.lost, { votes: f.number(held.votes), date: date(held.from) })}
                tag={held.won && held.to === null ? m.current : undefined}
                tone={held.won ? "you" : "muted"}
              />
            {/snippet}
          </Rows>
        {:else}<p class="t-base muted">{m.none}</p>{/if}
      </Card>
      <Card>
        <CardTitle title={m.where} />
        <Bars
          tone="you"
          most={100}
          rows={[
            { label: data.home.name, value: data.town, text: f.number(data.town) },
            ...data.regions
              .slice(0, 7)
              .map((region) => ({ label: game.name(region.place), value: region.known, text: f.number(region.known) })),
          ]}
        />
      </Card>
      <Card>
        <CardTitle title={m.who} />
        <KeyValues
          height={36}
          rows={data.opinion.map((points, crowd) => ({
            label: i18n.m.lists.groups[crowd]!,
            value: f.signed(points, 0),
            tone: points > 3 ? "positive" : points < -3 ? "critical" : "muted",
          }))}
        />
      </Card>
      <Card>
        <CardTitle title={m.party} />
        <Meter label={m.hold} value={data.hold} text={f.number(data.hold)} tone="you" />
        {#if data.leads}<p class="t-base body">{m.leadsIt}</p>{:else if data.party === null}<p class="t-base muted">
            {m.noParty}
          </p>{/if}
        <Button href="#/parties">{m.toParties}</Button>
        {#if data.promised.length}
          <CardTitle
            title={m.promised}
            note={data.judged ? fill(m.until, { date: date(data.judged) }) : undefined}
            small
          />
          <Rows items={data.promised} padding={6}>{#snippet row(law)}<ItemRow title={lawName(law)} />{/snippet}</Rows>
        {/if}
        {#if power.office}
          <CardTitle title={m.if} small />
          <Button variant="danger" onclick={() => (leaving = true)}>{m.resign}</Button>
        {/if}
      </Card>
    </div>
  </Board>
  <Dialog open={leaving} title={m.resign} onclose={() => (leaving = false)}>
    <p class="t-base body">{m.resignText}</p>
    {#snippet actions()}
      <Button onclick={() => (leaving = false)}>{m.stay}</Button>
      <Button
        variant="danger"
        onclick={async () => {
          if (await race.step({ do: "resign" }, m.resigned)) leaving = false;
        }}
      >
        {m.resign}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .offices {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: var(--space-8);
  }

  .offices button {
    min-height: 84px;
    border: 1px solid var(--line);
    border-radius: var(--radius-tile);
    background: none;
    padding: var(--space-10);
    text-align: left;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--space-8);
  }

  .offices button:hover,
  .offices button[aria-pressed="true"] {
    border-color: var(--ink);
  }

  .offices .had {
    background: var(--raised);
  }

  .offices .now {
    background: var(--you);
    color: var(--bg);
  }

  .chosen {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-16);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }
</style>
