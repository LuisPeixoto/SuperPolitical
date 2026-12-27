<script lang="ts">
  import Hemicycle from "../charts/Hemicycle.svelte";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { lawName, partyName, power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import Figures from "../world/Figures.svelte";
  import LocalLaws from "../world/LocalLaws.svelte";
  import LocalView from "../world/LocalView.svelte";
  import { race } from "../stores/race.svelte.ts";
  import { officeOf } from "../world/news.ts";
  import { seatsOf } from "../world/power.ts";
  import { date, portrait } from "../world/text.ts";
  import { ask as engine } from "../engine/client.ts";
  import type { PersonDetails } from "../engine/types.ts";

  /** A seat in the council of a city: bills, votes, what residents ask and the accounts of the city hall (GOV-01). */
  const m = $derived(i18n.m.council);
  const f = $derived(format());
  const office = $derived(power.office?.level === "town" ? power.office : null);
  let me = $state.raw<PersonDetails | null>(null);
  $effect(() => {
    void game.month;
    void engine("person", { id: null })
      .then((found) => (me = found))
      .catch(() => (me = null));
  });
  const rule = (kind: number) => power.rules?.asks.find((one) => one.number === kind);
  const strange = (value: number): [string, Tone] =>
    value > 55 ? [m.strange[2]!, "critical"] : value > 25 ? [m.strange[1]!, "warning"] : [m.strange[0]!, "positive"];
</script>

{#if !power.known}
  <div class="alone"><Loading lines={8} /></div>
{:else if !office?.council}
  <div class="alone">
    <EmptyState main title={m.title} text={i18n.m.power.refusals.noOffice} icon="laws">
      <Button href="#/me">{i18n.m.power.open}</Button>
    </EmptyState>
  </div>
{:else}
  {const council = $derived(office.council)}
  {const bill = $derived(office.bills.find((one) => one.author.you) ?? office.bills[0])}
  <Panel width={360} edge="right" label={m.title}>
    {#if me}
      <Portrait person={portrait(me)} name={me.name} shape="photo" size={324} height={300} />
      <div>
        <h2 class="t-card-title">{me.name}</h2>
        <p class="t-caption muted">
          {i18n.m.offices[office.office as "councillor"]?.[me.female ? 0 : 1]}, {office.place.name}
        </p>
      </div>
    {/if}
    <KeyValues
      rows={[
        {
          label: m.party,
          value: office.party === null ? m.noParty : partyName(council.parties[office.party]?.kind ?? null),
        },
        { label: m.fame, value: fill(i18n.m.measures.percent, { value: f.number(office.fame) }) },
        { label: i18n.m.power.capital, value: f.number(office.capital) },
      ]}
    />
  </Panel>
  <Board>
    <ScreenTitle title={m.title} sub={fill(m.sub, { count: council.members })}>
      <Figures>
        <Figure label={m.yours} value={f.number(office.bills.filter((one) => one.author.you).length)} />
        <Figure label={m.asks} value={f.number(office.asks.length)} />
      </Figures>
    </ScreenTitle>
    <div class="top">
      <Card>
        <CardTitle title={bill ? lawName(bill.law) : m.title}>
          {#if bill?.author.you}<Tag text={m.mine} tone="you" />{/if}
        </CardTitle>
        <div class="floor">
          <Hemicycle
            label={fill(i18n.m.vote.floor, { count: council.members })}
            parts={bill
              ? [
                  { value: bill.count.yes, tone: "positive" },
                  { value: bill.count.open, tone: "undecided" },
                  { value: bill.count.no, tone: "warning" },
                ]
              : seatsOf(council.parties, 0)}
            rows={council.members < 30 ? 3 : 4}
            seat={12}
            inner={90}
            outer={230}
            title={bill ? String(bill.count.yes) : undefined}
            sub={bill ? fill(i18n.m.cabinet.ofMembers, { count: bill.needed }) : undefined}
          />
          <div class="side">
            {#if bill}
              <p class="t-base body">{i18n.m.stagesOfLaw[bill.stage]}, {date(bill.due)}</p>
              <Button variant="primary" href="#/vote/{bill.number}">{i18n.m.laws.follow}</Button>
            {:else}<p class="t-base muted">{m.noBill}</p>{/if}
          </div>
        </div>
      </Card>
      <Card>
        <CardTitle title={m.asks} />
        {#if office.asks.length}
          <Rows items={office.asks} padding={8}>
            {#snippet row(one)}
              <ItemRow title={said(rule(one.kind)?.name)} text={said(rule(one.kind)?.note)}>
                {#if power.can("listen")}
                  <Button
                    size="small"
                    busy={power.busy}
                    onclick={() => power.act({ do: "answer", ask: one.number, yes: true }, i18n.m.hall.answered)}
                  >
                    {said(rule(one.kind)?.yes)}
                  </Button>
                {/if}
              </ItemRow>
            {/snippet}
          </Rows>
        {:else}<p class="t-detail muted">{m.noAsks}</p>{/if}
      </Card>
    </div>
    <div class="three">
      <Card>
        <CardTitle title={m.ideas} />
        <LocalView kind="town" id={office.place.id}>
          {#snippet children(data)}<LocalLaws
              {data}
              mine={power.can("propose")}
              label={m.propose}
              done={i18n.m.hall.proposed}
            />{/snippet}
        </LocalView>
      </Card>
      <Card>
        <CardTitle title={m.inspect} />
        <Rows items={(power.rules?.contracts ?? []).map((id, contract) => ({ id, contract }))} padding={8}>
          {#snippet row(one)}
            {const found = $derived(office.found.find((line) => line.contract === one.contract))}
            <ItemRow title={m.contracts[one.id] ?? one.id} text={found ? date(found.day) : undefined}>
              {#if found}<Tag
                  text={strange(found.strange)[0]}
                  tone={strange(found.strange)[1]}
                />{:else if power.can("inspect")}
                <Button
                  size="small"
                  busy={power.busy}
                  onclick={() => power.act({ do: "inspect", contract: one.contract }, m.looked)}
                >
                  {m.look}
                </Button>
              {/if}
            </ItemRow>
          {/snippet}
        </Rows>
      </Card>
      <Card>
        <CardTitle title={m.steps} />
        {#each [3, 6, 2, 0] as seat (seat)}
          {const step = $derived(race.career?.ladder.find((one) => one.seat === seat))}
          {#if step}
            <Meter
              label={officeOf(seat, true, me?.female)}
              value={step.asks ? (step.known * 100) / step.asks : 100}
              text={fill(m.reputation, { value: `${f.number(step.known)} / ${f.number(step.asks)}` })}
              tone="you"
            />
          {/if}
        {/each}
        <Button href="#/career">{i18n.m.votes.race.nav.career}</Button>
      </Card>
    </div>
  </Board>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .top {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: var(--gap-cards);
  }

  .floor {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    align-items: center;
    gap: var(--space-20);
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  @media (max-width: 1500px) {
    .top {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
