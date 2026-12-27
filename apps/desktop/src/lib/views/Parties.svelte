<script lang="ts">
  import { ask } from "../engine/client.ts";
  import IdeologyMap from "../charts/IdeologyMap.svelte";
  import type { GovernmentDetails, PartyInfo } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { partyName, partyShort, power, said } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Meter from "../ui/Meter.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { partyTone, sideOf, sideTone, spectrum } from "../world/power.ts";
  import PartyMark from "../world/PartyMark.svelte";
  import { people, portrait } from "../world/text.ts";

  /** The parties of a parliament: how strong they are, what they defend and who could work together (ELE-01, ELE-03). */
  const m = $derived(i18n.m.parties);
  const f = $derived(format());
  let chosen = $state<number | null>(null);
  /** Where the player stands, from what they believe about the state and about customs. */
  let me = $state.raw<{ country: number; beliefs: number[] } | null>(null);
  void ask("person", { id: null })
    .then((found) => (me = { country: found.country.id, beliefs: found.traits.beliefs }))
    .catch(() => {});
  const life = $derived(i18n.m.votes.partyLife);
  let changing = $state<number | null>(null);
  const join = async (party: PartyInfo) => {
    if (await race.step({ do: "join", party: party.at }, fill(life.joined, { name: partyName(party.kind) })))
      changing = null;
  };
  const present = (data: GovernmentDetails) =>
    [...data.parties].filter((one) => one.seats[0] > 0).sort((a, b) => b.seats[0] - a.seats[0]);
  const current = (one: PartyInfo) => {
    const kind = power.rules?.parties.find((party) => party.number === one.kind);
    return said(power.rules?.currents.find((line) => line.id === kind?.current)?.name);
  };
  const alike = (a: PartyInfo, b: PartyInfo) =>
    100 - Math.abs(a.economy - b.economy) * 0.6 - Math.abs(a.customs - b.customs) * 0.4;
</script>

<CountryView question="government">
  {#snippet children(data)}
    {const rows = $derived(present(data))}
    {const home = $derived(race.career?.country === game.subject)}
    {const mine = $derived(home ? (race.career?.party ?? null) : null)}
    {const one = $derived(data.parties.find((party) => party.at === (chosen ?? mine)) ?? rows[0])}
    {#snippet mark(row: PartyInfo)}<PartyMark party={row} />{/snippet}
    <Board>
      <ScreenTitle title={m.title} sub={fill(m.subOne, { place: game.name(data.place) })}>
        <CountryPicker />
        {#if home && !race.career?.founded}<Button variant="primary" href="#/found">{life.found}</Button>{/if}
      </ScreenTitle>
      <div class="top">
        <Card>
          <CardTitle title={m.forces} />
          <Table
            label={m.forces}
            {rows}
            id={(row: PartyInfo) => String(row.at)}
            onopen={(row: PartyInfo) => (chosen = row.at)}
            columns={[
              {
                key: "name",
                label: i18n.m.vote.party,
                icon: mark,
                width: 27,
                text: (row: PartyInfo) => partyName(row.kind),
                sort: (row: PartyInfo) => partyName(row.kind),
              },
              {
                key: "ideology",
                label: m.ideology,
                width: 27,
                text: (row: PartyInfo) => `${m.spectrum[spectrum(row)]}, ${current(row).toLocaleLowerCase()}`,
                sort: (row: PartyInfo) => row.economy,
              },
              {
                key: "seats",
                label: m.seats,
                width: 11,
                align: "right",
                text: (row: PartyInfo) => f.number(row.seats[0]),
                sort: (row: PartyInfo) => row.seats[0],
              },
              {
                key: "liked",
                label: m.liked,
                width: 11,
                align: "right",
                text: (row: PartyInfo) => f.percent(row.liked),
                sort: (row: PartyInfo) => row.liked,
              },
              {
                key: "funds",
                label: m.funds,
                width: 11,
                align: "right",
                text: (row: PartyInfo) => f.compact(row.funds),
                sort: (row: PartyInfo) => row.funds,
              },
              {
                key: "side",
                label: m.side,
                width: 13,
                align: "right",
                text: (row: PartyInfo) => m.sides[sideOf(row)],
                tone: (row: PartyInfo) => sideTone[sideOf(row)],
              },
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={m.map} note={m.mapNote} />
          <IdeologyMap
            label={m.map}
            parties={rows.map((party) => ({
              short: partyShort(party.kind),
              name: partyName(party.kind),
              economy: party.economy * 2 - 100,
              customs: party.customs * 2 - 100,
              seats: party.seats[0],
              tone: partyTone(party),
            }))}
            you={me?.country === game.subject
              ? { economy: me.beliefs[0]! * 2 - 100, customs: me.beliefs[1]! * 2 - 100, name: i18n.m.parties.you }
              : undefined}
            ends={{ left: m.state, right: m.market, top: m.traditional, bottom: m.liberal }}
          />
        </Card>
      </div>
      {#if one}
        <div class="three">
          <Card>
            <div class="head"><PartyMark party={one} size={46} /><CardTitle title={partyName(one.kind)} /></div>
            <p class="t-detail muted">{fill(m.detail, { year: one.founded, members: people(one.members) })}</p>
            <Meter
              label={m.near}
              value={one.bond}
              text={f.number(one.bond)}
              tone={one.bond > 60 ? "positive" : one.bond > 40 ? "warning" : "critical"}
            />
            <Meter label={m.liked} value={one.liked} text={f.percent(one.liked, 1)} tone="party-1" />
            {#if home && one.at === mine}
              <Meter
                label={life.follows}
                value={race.career?.hold ?? 0}
                text={f.number(race.career?.hold ?? 0)}
                tone="you"
              />
            {/if}
            {#if one.leader}
              <PersonRow
                person={portrait(one.leader)}
                name={one.leader.name}
                role={m.leads}
                note={`${m.spectrum[spectrum(one)]}, ${current(one).toLocaleLowerCase()}`}
              />
            {/if}
            {#if home}
              <div class="acts">
                {#if one.at === mine}
                  {#if !race.career?.leads}<Button busy={race.busy} onclick={() => race.step({ do: "lead" }, life.led)}>
                      {life.lead}
                    </Button>{/if}
                  <Button busy={race.busy} onclick={() => race.step({ do: "leave" }, life.left)}>{life.leave}</Button>
                {:else}
                  <Button busy={race.busy} onclick={() => (mine === null ? join(one) : (changing = one.at))}>
                    {mine === null ? life.join : life.switch}
                  </Button>
                {/if}
              </div>
            {/if}
          </Card>
          <Card>
            <CardTitle title={m.alliances} note={m.alliancesNote} />
            <ul>
              {#each rows
                .filter((party) => party.at !== one.at)
                .map((party) => ({ party, value: alike(one, party) }))
                .sort((a, b) => b.value - a.value)
                .slice(0, 5) as { party, value } (party.at)}
                <li>
                  <PartyMark {party} size={34} />
                  <Meter
                    small
                    label={partyName(party.kind)}
                    {value}
                    text={f.percent(value)}
                    tone={value > 75 ? "positive" : value > 55 ? "warning" : "critical"}
                  />
                </li>
              {/each}
            </ul>
          </Card>
          <Card>
            <CardTitle title={m.history} />
            <Bars
              tone="party-1"
              rows={one.past
                .slice(0, 7)
                .map(([year, seats]) => ({ label: String(year), value: seats, text: f.number(seats) }))}
            />
            <p class="t-detail muted">
              {fill(m.share, { value: f.number((one.seats[0] * 100) / Math.max(1, data.members[0]), 1) })}
            </p>
          </Card>
        </div>
      {/if}
    </Board>
    <Dialog open={changing !== null} title={life.switch} onclose={() => (changing = null)}>
      <p class="t-base body">{life.switchText}</p>
      {#snippet actions()}
        <Button onclick={() => (changing = null)}>{life.keep}</Button>
        <Button
          variant="primary"
          onclick={() => {
            const party = data.parties.find((other) => other.at === changing);
            if (party) void join(party);
          }}
        >
          {life.switch}
        </Button>
      {/snippet}
    </Dialog>
  {/snippet}
</CountryView>

<style>
  .top {
    display: grid;
    grid-template-columns: minmax(0, 5fr) minmax(0, 4fr);
    gap: var(--gap-cards);
  }

  .head,
  li {
    display: flex;
    align-items: center;
    gap: var(--space-12);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  li > :global(:last-child) {
    flex: 1;
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
    margin-top: auto;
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
