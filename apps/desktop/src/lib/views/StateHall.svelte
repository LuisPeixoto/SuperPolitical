<script lang="ts">
  import type { LocalsDetails } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { lawName, power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import LocalLaws from "../world/LocalLaws.svelte";
  import LocalView from "../world/LocalView.svelte";
  import Team from "../world/Team.svelte";
  import { markTone } from "../world/power.ts";
  import { date, people, portrait } from "../world/text.ts";

  /** A region from the desk of who governs it: its taxes, its police, its mayors and the talks with the capital (GOV-07). */
  let { region }: { region: number | null } = $props();
  const m = $derived(i18n.m.state);
  const f = $derived(format());
  const own = $derived(power.office?.level === "region" ? power.office.place.id : null);
  const home = $derived(game.info?.regions.findIndex((one) => one[1] === game.subject) ?? -1);
  const chosen = $derived(region ?? own ?? (home >= 0 ? home : null));
  const options = $derived(
    (game.info?.regions ?? [])
      .map((one, id) => ({ value: String(id), label: one[0], country: one[1] }))
      .filter((one) => chosen !== null && one.country === game.countryOf(chosen))
      .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
  );
  /** The capital talks to every region; a region only with the capital. */
  const talks = (id: number) =>
    own === id ||
    (power.office?.level === "nation" && power.can("negotiate") && game.countryOf(id) === power.office.country);
  type Mayor = LocalsDetails["mayors"][number];
</script>

{#if !power.known}
  <div class="alone"><Loading lines={8} /></div>
{:else if chosen === null}
  <div class="alone"><EmptyState main title={m.title} text={i18n.m.nav.noEconomyText} icon="government" /></div>
{:else}
  <LocalView kind="region" id={chosen}>
    {#snippet children(data)}
      {const mine = $derived(own === chosen)}
      <div class="screen">
        <div class="stage">
          <WorldMap
            label={data.place.name}
            layer="mood"
            selected={{ kind: "region", id: chosen }}
            focus={{ kind: "region", id: chosen }}
            onpick={(place) => place.kind === "town" && (location.hash = `/hall/${place.id}`)}
          />
          <div class="title">
            <Panel kind="float">
              <h1 class="t-title">{data.place.name}</h1>
              <span class="t-caption muted">
                {fill(m.sub, { towns: f.number(data.towns), people: people(data.people) })}
              </span>
              <Select
                label={m.choose}
                hideLabel
                {options}
                value={String(chosen)}
                onchange={(id) => (location.hash = `/state/${id}`)}
              />
            </Panel>
          </div>
        </div>
        <div class="board">
          <header>
            {#if data.holder}
              <PersonRow
                person={portrait(data.holder.person)}
                name={data.holder.person.name}
                role={i18n.m.offices.governor[data.holder.person.female ? 0 : 1]!}
                note={fill(m.holder, { date: date(data.holder.since) })}
                size={72}
              />
            {/if}
            <span class="tags">
              <Tag text={fill(m.approval, { value: f.percent(data.approval) })} tone={markTone(data.approval + 8)} />
              {#if data.bond !== null}
                <Tag text={fill(m.bond, { value: f.number(data.bond) })} tone={markTone(data.bond)} />
              {/if}
              {#if mine}<Tag text={m.yours} tone="you" />{/if}
            </span>
          </header>
          <div class="figures">
            <Card><Figure label={m.revenue} value={f.compact(data.revenue)} /></Card>
            <Card>
              <Figure
                label={m.debt}
                value={f.compact(data.debt)}
                valueTone={data.debt > data.revenue ? "critical" : undefined}
              />
            </Card>
            <Card><Figure label={m.cash} value={f.compact(data.cash)} /></Card>
            {#if mine && power.office?.council}
              <Card>
                <Figure
                  label={m.assembly}
                  value={fill(i18n.m.hall.councilOf, {
                    inside: power.office.council.inside,
                    members: power.office.council.members,
                  })}
                  valueTone="positive"
                />
              </Card>
            {/if}
          </div>
          <div class="pair">
            <Card>
              <CardTitle title={m.decides} />
              <LocalLaws {data} {mine} label={m.propose} done={m.proposed} />
              <p class="t-detail muted">{m.decidesNote}</p>
            </Card>
            <Card>
              <CardTitle title={m.talks} />
              <Rows items={(power.rules?.talks ?? []).map((id, topic) => ({ id, topic }))} padding={10}>
                {#snippet row(talk)}
                  {const last = $derived(
                    power.office?.talks.find((one) => one.region === chosen && one.topic === talk.topic),
                  )}
                  <ItemRow title={m.talkNames[talk.id]![0]} text={m.talkNames[talk.id]![1]}>
                    {#if last}
                      <Tag
                        text={m.talkStates[last.state]!}
                        tone={(["warning", "positive", "critical"] as Tone[])[last.state]}
                      />
                    {:else if talks(chosen)}
                      <Button
                        size="small"
                        busy={power.busy}
                        onclick={() => power.act({ do: "negotiate", region: chosen, topic: talk.topic })}
                      >
                        {m.negotiate}
                      </Button>
                    {/if}
                  </ItemRow>
                {/snippet}
              </Rows>
            </Card>
          </div>
          <div class="pair">
            {#if mine && power.office}
              <Card>
                <CardTitle title={m.team} />
                <Team team={power.office.team} />
                {#if power.office.bills.length}
                  <CardTitle title={m.bills} small />
                  <Rows items={power.office.bills} padding={6}>
                    {#snippet row(bill)}
                      <ItemRow title={lawName(bill.law)} text={i18n.m.stagesOfLaw[bill.stage]}>
                        <Button size="small" href="#/vote/{bill.number}">{i18n.m.laws.follow}</Button>
                      </ItemRow>
                    {/snippet}
                  </Rows>
                {/if}
              </Card>
            {/if}
            <Card>
              <CardTitle title={m.mayors} />
              <Table
                label={m.mayors}
                rows={data.mayors}
                id={(row: Mayor) => String(row.town.id)}
                onopen={(row: Mayor) => (location.hash = `/hall/${row.town.id}`)}
                columns={[
                  {
                    key: "city",
                    label: m.city,
                    width: 48,
                    text: (row: Mayor) => row.town.name,
                    sort: (row: Mayor) => row.town.name,
                  },
                  {
                    key: "support",
                    label: m.support,
                    width: 22,
                    align: "right",
                    text: (row: Mayor) => f.percent(row.approval),
                    sort: (row: Mayor) => row.approval,
                    tone: (row: Mayor) => markTone(row.approval + 8),
                  },
                  { key: "asks", label: m.asks, width: 30, align: "right", text: (row: Mayor) => m.asksAre[row.asks]! },
                ]}
              />
            </Card>
          </div>
        </div>
      </div>
    {/snippet}
  </LocalView>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .stage {
    position: relative;
    width: 44%;
    flex: none;
    border-right: 1px solid var(--line);
  }

  .title {
    position: absolute;
    left: 20px;
    top: 18px;
  }

  .board {
    flex: 1;
    min-width: 0;
    padding: var(--page-padding);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-12);
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--gap-cards);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(330px, 1fr));
    gap: var(--gap-cards);
  }

  @media (max-width: 1500px) {
    .stage {
      width: 34%;
    }
  }
</style>
