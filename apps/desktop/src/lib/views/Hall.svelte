<script lang="ts">
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import Figures from "../world/Figures.svelte";
  import LocalLaws from "../world/LocalLaws.svelte";
  import LocalView from "../world/LocalView.svelte";
  import Team from "../world/Team.svelte";
  import { markTone } from "../world/power.ts";
  import { date, people, portrait } from "../world/text.ts";
  import TownSearch from "../world/TownSearch.svelte";

  /** A city from the desk of its mayor: what people ask today, where the money goes and what is out of reach (GOV-01). */
  let { town }: { town: number | null } = $props();
  const m = $derived(i18n.m.hall);
  const f = $derived(format());
  const own = $derived(power.office?.level === "town" && power.office.governs ? power.office.place.id : null);
  const chosen = $derived(town ?? own ?? game.town);
  const icons = ["health", "education", "infrastructure", "environment", "energy", "world", "safety", "social"];
  const ask = (kind: number) => power.rules?.asks.find((one) => one.number === kind);
  /** The division the player is trying, out of 250. */
  let shares = $state<number[] | null>(null);
  const sum = (all: number[]) => all.reduce((a, b) => a + b, 0);
</script>

{#if !power.known}
  <div class="alone"><Loading lines={8} /></div>
{:else if chosen === null}
  <div class="alone">
    <EmptyState main title={m.choose} text={i18n.m.nav.noEconomyText} icon="government">
      <TownSearch label={m.choose} onpick={(place) => (location.hash = `/hall/${place.id}`)} />
    </EmptyState>
  </div>
{:else}
  <LocalView kind="town" id={chosen}>
    {#snippet children(data)}
      {const mine = $derived(own === chosen)}
      {const office = $derived(mine ? power.office : null)}
      {const division = $derived(shares ?? data.choice ?? [])}
      <Panel width={360} edge="right" label={data.place.name}>
        {#if data.holder}
          <Portrait
            person={portrait(data.holder.person)}
            name={data.holder.person.name}
            shape="photo"
            size={324}
            height={300}
          />
          <div>
            <h2 class="t-card-title">{fill(m.hall, { place: data.place.name })}</h2>
            <p class="t-caption muted">
              <a href="#/person/{data.holder.person.id}">{data.holder.person.name}</a>, {i18n.m.offices.mayor[
                data.holder.person.female ? 0 : 1
              ]!.toLocaleLowerCase()}
            </p>
          </div>
        {/if}
        <Meter
          label={i18n.m.laws.with.split(" ")[0]!}
          value={data.approval}
          text={f.percent(data.approval)}
          tone={mine ? "you" : markTone(data.approval + 8)}
        />
        <KeyValues
          rows={[
            { label: m.revenue, value: f.compact(data.revenue) },
            { label: i18n.m.state.debt, value: f.compact(data.debt) },
            { label: m.servants, value: people(data.servants) },
            ...(office?.council
              ? [
                  {
                    label: m.council,
                    value: fill(m.councilOf, { inside: office.council.inside, members: office.council.members }),
                    tone: "positive" as const,
                  },
                ]
              : []),
            ...(data.holder ? [{ label: m.days, value: f.number((game.day ?? 0) - data.holder.since) }] : []),
          ]}
        />
        <TownSearch label={m.choose} onpick={(place) => (location.hash = `/hall/${place.id}`)} />
      </Panel>
      <Board>
        <ScreenTitle title={mine ? m.title : data.place.name} sub={game.day === undefined ? "" : date(game.day)}>
          <Figures>
            {#if office}<Figure label={m.asks} value={f.number(office.asks.length)} />{/if}
            <Figure label={m.cash} value={f.compact(data.cash)} valueTone="warning" />
          </Figures>
        </ScreenTitle>
        {#if office}
          {#if office.asks.length}
            <div class="three">
              {#each office.asks as one (one.number)}
                {const rule = $derived(ask(one.kind))}
                <Card>
                  <div class="ask">
                    <span class="mark"><Icon name={icons[rule?.service ?? 2]!} size={20} /></span>
                    <div>
                      <strong class="t-card-title-small">{said(rule?.name)}</strong>
                      <p class="t-caption muted">{fill(m.until, { date: date(one.due) })}</p>
                    </div>
                  </div>
                  <p class="t-base body">{said(rule?.note)}</p>
                  <div class="two">
                    <Button
                      variant="primary"
                      full
                      busy={power.busy}
                      onclick={() => power.act({ do: "answer", ask: one.number, yes: true }, m.answered)}
                    >
                      {said(rule?.yes)}
                    </Button>
                    <Button
                      full
                      busy={power.busy}
                      onclick={() => power.act({ do: "answer", ask: one.number, yes: false }, m.answered)}
                    >
                      {said(rule?.no)}
                    </Button>
                  </div>
                </Card>
              {/each}
            </div>
          {:else}<Card><p class="t-base muted">{m.noAsks}</p></Card>{/if}
        {/if}
        <div class="three">
          <Card>
            <CardTitle title={m.budget} note={fill(m.budgetOf, { value: f.compact(data.spending) })} />
            {#each division as share, at (at)}
              {#if mine}
                <Slider
                  label={m.services[at]!}
                  value={share}
                  max={150}
                  text={f.percent(share / 2.5)}
                  oninput={(value) => (shares = division.map((old, index) => (index === at ? value : old)))}
                />
              {:else}
                <Meter small label={m.services[at]!} value={share / 1.2} text={f.percent(share / 2.5)} />
              {/if}
            {/each}
            {#if mine}
              <p class="t-detail muted">{m.law} {fill(m.sum, { value: f.number(sum(division) / 2.5) })}</p>
              <Button
                variant="soft"
                disabled={!shares || sum(division) !== 250}
                busy={power.busy}
                onclick={async () => {
                  if (shares && (await power.act({ do: "divide", shares: [...shares] }, m.saved))) shares = null;
                }}
              >
                {m.save}
              </Button>
            {/if}
          </Card>
          <Card>
            <CardTitle title={m.rules} />
            <LocalLaws {data} {mine} label={m.propose} done={m.proposed} />
          </Card>
          <div class="stack">
            {#if office}
              <Card>
                <CardTitle title={m.team} />
                <Team team={office.team} />
              </Card>
            {/if}
            <Card>
              <CardTitle title={m.quarters} />
              <Table
                label={m.quarters}
                rows={data.neighbourhoods}
                id={(row) => row.name + row.people}
                columns={[
                  { key: "name", label: m.quarter, width: 65, text: (row) => row.name },
                  {
                    key: "people",
                    label: i18n.m.place.people,
                    width: 35,
                    align: "right",
                    text: (row) => people(row.people),
                    sort: (row) => row.people,
                  },
                ]}
              />
            </Card>
          </div>
        </div>
        <Card>
          <CardTitle title={m.outside} note={m.outsideNote} />
          <Rows items={m.outsideRows.map(([title, text]) => ({ title: title!, text: text! }))} padding={6}>
            {#snippet row(one)}<ItemRow title={one.title} text={one.text} />{/snippet}
          </Rows>
        </Card>
      </Board>
    {/snippet}
  </LocalView>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  a {
    color: inherit;
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .ask {
    display: flex;
    gap: var(--space-12);
    align-items: center;
  }

  .mark {
    width: 40px;
    height: 40px;
    flex: none;
    border-radius: var(--radius-pill);
    border: 1px solid var(--line-strong);
    display: grid;
    place-items: center;
  }

  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-8);
    margin-top: auto;
  }
</style>
