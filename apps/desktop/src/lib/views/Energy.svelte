<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import Ring from "../charts/Ring.svelte";
  import type { EnergyDetails, PlantInfo } from "../engine/affairs.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Mark } from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import Rows from "../ui/Rows.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import { said, sourceOf } from "../world/affairs.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { companyName } from "../world/economy.ts";

  /** Where the power comes from, whether it is enough, and what is under and over the land (INF-05, INF-06). */
  const m = $derived(i18n.m.affairs.energy);
  const f = $derived(format());
  type Resource = EnergyDetails["resources"][number];
  let picked = $state<(number | null)[]>([null, null, null]);
  const color = (source: number): Tone => (sourceOf(source)?.tone ?? "muted") as Tone;
  const gigawatts = (power: number) => `${f.number(power / 1000, power < 10_000 ? 1 : 0)} GW`;
  const units = (of: Resource) => m.units[world.rules?.resources[of.resource]?.unit ?? "t"] ?? "";
  /** Amounts come in the unit of the file: thousands or millions of what the words say. */
  const sizes = [1, 1, 1e6, 1, 1e6, 1, 1e3, 1e3, 1e3, 1, 1e5, 1e5, 1e3];
  const amount = (of: Resource, value: number) =>
    value ? `${f.compact(value * sizes[of.resource]!)} ${units(of)}` : "";
  const projectTitle = (one: PlantInfo) =>
    fill(m.project, { source: said(sourceOf(one.source)), region: one.region.name });
  const pin = (one: { source: number; at: [number, number] | null; region: { name: string } }, key: string): Mark[] =>
    one.at
      ? [
          {
            key,
            longitude: one.at[0],
            latitude: one.at[1],
            icon: "energy",
            tone: color(one.source),
            label: `${said(sourceOf(one.source))}, ${one.region.name}`,
          },
        ]
      : [];
  const marks = (data: EnergyDetails): Mark[] => [
    ...data.places.flatMap((one) => pin(one, `place${one.source}`)),
    ...data.plants.flatMap((one) => pin(one, `plant${one.number}`)),
  ];
  const level = (risk: number): [string, Tone] =>
    risk < 34 ? [m.levels[0]!, "positive"] : risk < 67 ? [m.levels[1]!, "warning"] : [m.levels[2]!, "critical"];
  /** What a choice costs or brings in a year, over the production of the country. */
  const rates = [9, 3, 5];
  function told(data: EnergyDetails, which: number, value: number): string {
    const now = which === 0 ? 500 - value : value;
    if (now === 0) return which === 0 ? m.fuel.same : m.nothing;
    const money = f.money((data.product * Math.abs(now) * rates[which]!) / 1e6, data.coin);
    if (which === 0) return fill(now > 0 ? m.fuel.cheap : m.fuel.dear, { money });
    return fill(which === 1 ? m.costs : m.earns, { money });
  }
  /** Water or margin of the last months. One month alone is still a line. */
  function line(data: EnergyDetails, at: 0 | 1): number[] {
    const values = data.past.map((one) => one[at]);
    return values.length > 1 ? values : [values[0] ?? 0, values[0] ?? 0];
  }
</script>

<CountryView question="energy">
  {#snippet children(data)}
    {const mine = $derived(world.governs(data.place.id))}
    {const [risk, riskTone] = $derived(level(data.risk))}
    {const parts = $derived(
      data.mix
        .map((value, source) => ({ value, source }))
        .filter((one) => one.value >= 0.5)
        .sort((a, b) => b.value - a.value),
    )}
    <div class="screen">
      <div class="stage">
        <WorldMap
          label={m.title}
          only={data.place.id}
          selected={{ kind: "country", id: data.place.id }}
          focus={{ kind: "country", id: data.place.id }}
          marks={marks(data)}
        />
        <div class="title">
          <Panel kind="float">
            <h1 class="t-title">{m.title}</h1>
            <span class="t-caption muted">{fill(m.sub, { place: game.name(data.place) })}</span>
            <CountryPicker />
          </Panel>
        </div>
        <div class="legend">
          <Panel kind="float">
            <p class="t-caption muted">{m.pins}</p>
            <Legend
              items={data.places.map((one) => ({ label: said(sourceOf(one.source)), tone: color(one.source) }))}
            />
          </Panel>
        </div>
      </div>
      <div class="board">
        <div class="two">
          <Card>
            <CardTitle title={m.mix} note={fill(m.clean, { value: f.percent(data.clean) })} />
            <div class="mix">
              <Ring
                label={m.mix}
                size={190}
                title={gigawatts(data.all)}
                sub={m.capacity}
                parts={parts.map((one) => ({
                  value: one.value,
                  tone: color(one.source),
                  label: said(sourceOf(one.source)),
                }))}
              />
              <Legend
                items={parts.map((one) => ({
                  label: `${said(sourceOf(one.source))} ${f.percent(one.value)}`,
                  tone: color(one.source),
                }))}
              />
            </div>
            {#if !data.known}<p class="t-caption muted">{m.estimated}</p>{/if}
          </Card>
          <Card>
            <CardTitle title={m.risk}><Tag text={risk} tone={riskTone} /></CardTitle>
            <LineChart
              label={m.water}
              height={160}
              min={Math.min(-10, ...data.past.map((one) => one[1]))}
              max={100}
              ticks={[0, 50, 100]}
              format={(value) => f.percent(value)}
              labels={data.past.length > 1
                ? [
                    f.monthShort(asDate((game.day ?? 0) - (data.past.length - 1) * 30)),
                    f.monthShort(asDate(game.day ?? 0)),
                  ]
                : [f.monthShort(asDate(game.day ?? 0))]}
              series={[
                { values: line(data, 0), tone: "party-1" },
                { values: line(data, 1).map((value) => Math.min(100, value)), tone: "warning" },
              ]}
            />
            <Legend
              items={[
                { label: `${m.waterLine} ${f.percent(data.water)}`, tone: "party-1" },
                { label: `${m.marginLine} ${f.percent(data.margin)}`, tone: "warning" },
              ]}
            />
            <p class="t-detail muted">
              {data.short ? fill(m.short, { months: f.plural(m.months, data.short) }) : m.waterText}
            </p>
          </Card>
        </div>
        <Card>
          <CardTitle title={m.resources} />
          <Table
            label={m.resources}
            rows={data.resources}
            id={(row: Resource) => String(row.resource)}
            columns={[
              {
                key: "name",
                label: m.resource,
                width: 17,
                text: (row: Resource) => said(world.rules?.resources[row.resource]),
              },
              {
                key: "left",
                label: m.left,
                width: 23,
                align: "right",
                text: (row: Resource) =>
                  row.left ? amount(row, row.left) : fill(m.share, { value: f.percent(row.share, 1) }),
              },
              {
                key: "taken",
                label: m.yearly,
                width: 18,
                align: "right",
                text: (row: Resource) => amount(row, row.taken),
              },
              {
                key: "price",
                label: m.price,
                width: 12,
                align: "right",
                text: (row: Resource) => (row.cost ? f.money(row.price, "USD") : ""),
              },
              {
                key: "cost",
                label: m.costOf,
                width: 12,
                align: "right",
                text: (row: Resource) => (row.cost ? f.money(row.cost, "USD") : ""),
              },
              {
                key: "until",
                label: m.until,
                width: 9,
                align: "right",
                text: (row: Resource) => (row.until === null ? "" : row.until > 2200 ? "2200+" : String(row.until)),
              },
              {
                key: "owner",
                label: m.owner,
                width: 21,
                text: (row: Resource) => (row.resource > 8 ? "" : row.owner ? companyName(row.owner) : m.noOwner),
              },
            ]}
          />
          <p class="t-caption muted">{m.approx}</p>
        </Card>
        <div class="two">
          <Card>
            <CardTitle title={mine ? m.projects : m.building} />
            <Rows items={data.plants} label={m.building} tall>
              {#snippet row(one)}
                <ItemRow
                  title={projectTitle(one)}
                  text={gigawatts(one.power)}
                  tag={fill(m.ready, { date: asDate(one.ready).getUTCFullYear() })}
                  tone="party-1"
                />
              {/snippet}
            </Rows>
            {#if !data.plants.length && !mine}<p class="t-detail muted">{m.noBuilding}</p>{/if}
            {#if mine}
              <Rows items={data.projects} label={m.projects} tall>
                {#snippet row(one)}
                  <ItemRow
                    title={projectTitle(one)}
                    text={`${gigawatts(one.power)}, ${fill(m.projectText, {
                      money: f.money(one.price, data.coin),
                      carbon: sourceOf(one.source)?.carbon ?? 0,
                    })}`}
                  >
                    <Button
                      size="small"
                      busy={world.busy}
                      onclick={() => world.deal({ world: "plant", source: one.source, power: one.power }, m.approved)}
                    >
                      {m.approve}
                    </Button>
                  </ItemRow>
                {/snippet}
              </Rows>
            {/if}
          </Card>
          <Card>
            <CardTitle title={m.choices} />
            {#each m.choice as label, which (label)}
              {const value = $derived(picked[which] ?? data.choices[which]!)}
              <div class="choice">
                <Slider
                  {label}
                  max={1000}
                  step={25}
                  disabled={!mine}
                  {value}
                  text={told(data, which, value)}
                  oninput={(now) => (picked[which] = now)}
                />
                {#if mine && value !== data.choices[which]}
                  <Button
                    size="small"
                    busy={world.busy}
                    onclick={async () => {
                      await world.deal({ world: "energy", which, value }, m.applied);
                      picked[which] = null;
                    }}
                  >
                    {m.apply}
                  </Button>
                {/if}
              </div>
            {/each}
          </Card>
        </div>
      </div>
    </div>
  {/snippet}
</CountryView>

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .stage {
    position: relative;
    flex: 5 1 0;
    min-width: 0;
  }

  .title,
  .legend {
    position: absolute;
    left: 20px;
  }

  .title {
    top: 18px;
    max-width: 340px;
  }

  .legend {
    right: 20px;
    bottom: 16px;
  }

  .board {
    flex: 6 1 0;
    min-width: 0;
    padding: var(--space-16) var(--space-18);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
    border-left: 1px solid var(--line);
  }

  .board > :global(*) {
    flex-shrink: 0;
  }

  .two {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--gap-cards);
  }

  .mix {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-18);
  }

  .choice {
    display: flex;
    align-items: end;
    gap: var(--space-10);
  }

  .choice > :global(:first-child) {
    flex: 1;
  }
</style>
