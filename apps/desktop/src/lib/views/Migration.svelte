<script lang="ts">
  import type { MigrationDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Arc } from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import { conflictOf, said } from "../world/affairs.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { people } from "../world/text.ts";

  /** Who arrives in a country, who leaves it, who moves inside it and why (SOC-03). */
  const m = $derived(i18n.m.migration);
  const policy = $derived(i18n.m.affairs.migration);
  let picked = $state<(number | null)[]>([null, null, null, null]);
  type Town = MigrationDetails["growing"][number];
  const f = $derived(format());
  const label = (id: number) => game.info?.countries[id]?.label ?? [0, 0];
  function arcs(data: MigrationDetails): Arc[] {
    const here = label(data.place.id);
    const most = Math.max(1, ...data.from.map((one) => one.people), ...data.to.map((one) => one.people));
    const name = (one: { place: MigrationDetails["place"]; people: number }) =>
      `${game.name(one.place)} ${people(one.people)}`;
    return [
      ...data.to.slice(0, 7).map((one): Arc => ({
        from: here,
        to: label(one.place.id),
        tone: "critical",
        weight: one.people / most,
        label: name(one),
      })),
      ...data.from.slice(0, 7).map((one): Arc => ({
        from: here,
        to: label(one.place.id),
        tone: "positive",
        weight: one.people / most,
        label: name(one),
      })),
    ];
  }
  const rows = (places: MigrationDetails["from"], tone: "positive" | "critical") =>
    places
      .slice(0, 8)
      .map((one) => ({ label: game.name(one.place), value: one.people, text: people(one.people), tone }));
</script>

<CountryView question="migration">
  {#snippet children(data)}
    {const lines = $derived(arcs(data))}
    {const mine = $derived(world.governs(data.place.id))}
    {const net = $derived(data.arrived - data.left)}
    <div class="screen">
      <div class="main">
        <div class="stage">
          <WorldMap
            label={m.title}
            mine={data.place.id}
            arcs={lines}
            onpick={(place) => place.kind === "country" && (game.country = place.id)}
          />
          <div class="title">
            <Panel kind="float">
              <h1 class="t-title">{m.title}</h1>
              <span class="t-caption muted">
                {fill(m.sub, { place: game.name(data.place), when: data.wholeYear ? m.year : m.soFar })}
              </span>
              <CountryPicker />
            </Panel>
          </div>
          <div class="legend">
            <Panel kind="float">
              <Legend
                items={[
                  { label: m.arrive, tone: "positive" },
                  { label: m.leave, tone: "critical" },
                ]}
              />
            </Panel>
          </div>
        </div>
        <div class="below">
          <section>
            <CardTitle title={m.inside} note={m.insideNote} />
            <Bars
              rows={[...data.regions]
                .sort((a, b) => Math.abs(b.net) - Math.abs(a.net))
                .slice(0, 6)
                .map((one) => ({
                  label: one.place.name,
                  value: one.net,
                  text: f.signed(one.net),
                  tone: one.net >= 0 ? "party-1" : "critical",
                }))}
            />
          </section>
          <section>
            <CardTitle title={m.why} />
            <Bars
              tone="warning"
              rows={data.reasons
                .map((value, at) => ({ label: i18n.m.lists.reasons[at]!, value, text: f.percent(value) }))
                .sort((a, b) => b.value - a.value)}
            />
          </section>
          <section>
            <CardTitle title={m.growing} note={m.since} />
            {@render towns(data.growing.slice(0, 5), m.growing)}
          </section>
        </div>
      </div>
      <Panel width={400} label={m.balance}>
        <div class="row">
          <Figure label={m.arrive} value={people(data.arrived)} valueTone="positive" />
          <Figure label={m.leave} value={people(data.left)} valueTone="critical" />
          <Figure label={m.balance} value={`${net > 0 ? "+" : ""}${f.compact(net)}`} />
        </div>
        <CardTitle title={policy.policy}>
          <Tag
            text={`${policy.open} ${f.percent(data.policy.open)}`}
            tone={data.policy.open >= 100 ? "positive" : "warning"}
          />
        </CardTitle>
        {#each policy.doors as name, which (name)}
          {const value = $derived(picked[which] ?? data.policy.doors[which]!)}
          <div class="door">
            <Slider
              label={name}
              step={5}
              disabled={!mine}
              {value}
              text={f.number(value)}
              oninput={(now) => (picked[which] = now)}
            />
            {#if mine && value !== data.policy.doors[which]}
              <Button
                size="small"
                busy={world.busy}
                onclick={async () => {
                  await world.deal({ world: "door", which, value }, policy.applied);
                  picked[which] = null;
                }}
              >
                {policy.apply}
              </Button>
            {/if}
          </div>
        {/each}
        <KeyValues height={32} rows={[{ label: policy.refugees, value: people(data.policy.refugees) }]} />
        {#if data.policy.running.length}
          <CardTitle title={policy.running} small />
          <Bars rows={rows(data.policy.running, "positive")} />
        {/if}
        <CardTitle title={policy.crises} small />
        {#each data.policy.crises.slice(0, 3) as one (one.number)}
          <ItemRow
            title={game.name(one.place)}
            text={said(conflictOf(one.kind))}
            tag={people(one.people)}
            tone="critical"
          />
        {:else}<p class="t-detail muted">{policy.none}</p>{/each}
        <CardTitle title={m.from} small />
        <Bars rows={rows(data.from, "positive")} />
        <CardTitle title={m.to} small />
        <Bars rows={rows(data.to, "critical")} />
        <CardTitle title={m.shrinking} small />
        {@render towns(data.shrinking, m.shrinking)}
      </Panel>
    </div>
  {/snippet}
</CountryView>

{#snippet towns(rows: readonly Town[], label: string)}
  <Table
    {label}
    {rows}
    id={(row: Town) => String(row.place.id)}
    onopen={(row: Town) => (location.hash = `/city/${row.place.id}`)}
    columns={[
      { key: "name", label: m.city, width: 44, text: (row: Town) => row.place.name },
      { key: "people", label: m.people, width: 31, align: "right", text: (row: Town) => people(row.people) },
      {
        key: "growth",
        label: m.aYear,
        width: 25,
        align: "right",
        text: (row: Town) => `${f.signed(row.growth)}%`,
        tone: (row: Town) => (row.growth >= 0 ? "positive" : "critical"),
      },
    ]}
  />
{/snippet}

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .title,
  .legend {
    position: absolute;
    left: 20px;
  }

  .title {
    top: 18px;
    max-width: 380px;
  }

  .legend {
    bottom: 16px;
  }

  .below {
    flex: none;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-26);
    padding: var(--space-16) var(--space-20);
    border-top: 1px solid var(--line);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    min-width: 0;
  }

  .door {
    display: flex;
    align-items: end;
    gap: var(--space-10);
  }

  .door > :global(:first-child) {
    flex: 1;
  }

  .row {
    display: flex;
    gap: var(--space-20);
    flex-wrap: wrap;
  }
</style>
