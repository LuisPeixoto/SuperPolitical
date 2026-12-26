<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import type { EnvironmentDetails } from "../engine/horizon.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Mark } from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Legend from "../ui/Legend.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import type { Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { levelTone } from "../world/affairs.ts";
  import { danger, told } from "../world/horizon.ts";
  import { date, people, portrait } from "../world/text.ts";

  /** Forests, air, dangers of nature and the rules that change them (INF-07, INF-08, INF-09, MUN-05). */
  const m = $derived(i18n.m.horizon.environment);
  const f = $derived(format());
  const shades: Tone[] = ["positive", "warning", "critical"];
  const level = (value: number) => shades[value > 160 ? 2 : value > 70 ? 1 : 0]!;
  const held = (data: EnvironmentDetails) => new Map(data.regions.map((one) => [one.region, level(one.level)]));
  function marks(data: EnvironmentDetails): Mark[] {
    return data.recent.slice(0, 5).flatMap((one) => {
      const at = game.info?.regions[one.region.id];
      return at
        ? [
            {
              key: one.number,
              longitude: at[2] / 1e5,
              latitude: at[3] / 1e5,
              icon: danger(one.kind)?.icon ?? "alert",
              tone: one.strength > 60 ? ("critical" as Tone) : ("warning" as Tone),
              label: `${told(danger(one.kind))}, ${one.region.name}`,
              onopen: () => (location.hash = `/news/${one.event}`),
            },
          ]
        : [];
    });
  }
  const change = (now: number, before: number) => (before ? `${f.signed(((now - before) * 100) / before, 0)}%` : "");
  const top = (data: EnvironmentDetails) => Math.ceil(data.paths[2].at(-1)! * 2) / 2;
  let later: ReturnType<typeof setTimeout> | undefined;
  let moved = $state<Record<number, number>>({});
  function move(which: number, value: number) {
    moved = { ...moved, [which]: value };
    clearTimeout(later);
    later = setTimeout(async () => {
      await horizon.plan({ plan: "rule", which, level: value });
      moved = {};
    }, 450);
  }
</script>

<CountryView question="environment">
  {#snippet children(data)}
    <div class="screen">
      <div class="stage">
        <WorldMap
          label={i18n.m.world.map}
          focus={{ kind: "country", id: data.place.id }}
          only={data.place.id}
          held={held(data)}
          marks={marks(data)}
        />
        <div class="title">
          <Panel kind="float">
            <h1 class="t-title-side">{m.title}: {game.name(data.place)}</h1>
            <p class="t-base muted">{m.sub}</p>
            <CountryPicker />
          </Panel>
        </div>
        <div class="legend">
          <Panel kind="float">
            <Legend items={m.legend.map((label, at) => ({ label, tone: shades[at]! }))} />
          </Panel>
        </div>
      </div>
      <div class="board">
        <div class="figures">
          <Card>
            <Figure
              label={m.cleared}
              value={fill(m.area, { value: f.number(data.cleared) })}
              change={change(data.cleared, data.clearedBefore)}
              changeTone={data.cleared <= data.clearedBefore ? "positive" : "critical"}
            />
          </Card>
          <Card>
            <Figure
              label={m.emissions}
              value={fill(m.tonnes, { value: f.compact(data.emissions) })}
              change={change(data.emissions, data.emissionsBefore)}
              changeTone={data.emissions <= data.emissionsBefore ? "positive" : "critical"}
            />
          </Card>
          <Card>
            <Figure
              label={m.warming}
              value={fill(m.warmingOf, { value: f.number(data.warming, 2) })}
              change={f.signed(data.warming - data.warmingBefore, 2)}
              changeTone="critical"
            />
          </Card>
          <Card><Figure label={m.recycled} value={f.percent(data.recycled)} /></Card>
        </div>
        <div class="pair">
          <Card>
            <CardTitle title={m.path} />
            {const past = $derived(
              data.past.length > 1 ? data.past.map((one) => one[1]) : [data.warming, data.warming],
            )}
            {const from = $derived(data.past[0]?.[0] ?? data.year)}
            <LineChart
              label={m.path}
              series={[{ values: past, tone: "ink" }]}
              min={1}
              max={top(data)}
              ticks={[1, (1 + top(data)) / 2, top(data)]}
              labels={[String(from), String(Math.round((from + 2050) / 2)), "2050"]}
              format={(value) => f.number(value, 1)}
              fan={{
                from: Math.max(0.1, (data.year - from) / Math.max(1, 2050 - from)),
                low: data.paths[0],
                middle: data.paths[1],
                high: data.paths[2],
              }}
              height={170}
            />
            <p class="t-detail muted">{m.pathNote}</p>
          </Card>
          <Card>
            <CardTitle title={m.dangers} />
            <Table
              label={m.dangers}
              rows={data.dangers}
              id={(row) => String(row.kind)}
              onopen={(row) => (location.hash = `/region/${row.region.id}`)}
              columns={[
                { key: "kind", label: m.danger, width: 28, text: (row) => told(danger(row.kind)) },
                { key: "where", label: m.where, width: 32, text: (row) => row.region.name },
                {
                  key: "chance",
                  label: m.chance,
                  width: 18,
                  align: "right",
                  text: (row) => f.percent(row.chance),
                  tone: (row) => (row.chance > 50 ? "critical" : row.chance > 20 ? "warning" : undefined),
                },
                { key: "cost", label: m.cost, width: 22, align: "right", text: (row) => f.money(row.cost, data.coin) },
              ]}
            />
          </Card>
          <Card>
            <CardTitle title={m.recent} />
            {#if data.recent.length}
              <Rows items={data.recent.slice(0, 4)} padding={10}>
                {#snippet row(one)}
                  <a href="#/news/{one.event}">
                    <ItemRow
                      title={`${told(danger(one.kind))}, ${one.region.name}`}
                      text={fill(m.recentText, {
                        date: date(one.day),
                        dead: f.number(one.dead),
                        homeless: people(one.homeless),
                        cost: f.money(one.cost, data.coin),
                      })}
                      icon={danger(one.kind)?.icon}
                      tone={one.strength > 60 ? "critical" : "warning"}
                    />
                  </a>
                {/snippet}
              </Rows>
            {:else}<p class="t-base muted">{m.noRecent}</p>{/if}
          </Card>
          <Card>
            <CardTitle title={m.rules} />
            {#each horizon.rules?.progress.rules ?? [] as rule, at (rule.id)}
              {const value = $derived(moved[at] ?? data.rules[at] ?? 0)}
              {#if data.mine}
                <Slider
                  label={told(rule)}
                  {value}
                  text={at === 0 && moved[at] === undefined
                    ? fill(m.inspectors, { count: f.number(data.inspectors) })
                    : f.number(value)}
                  oninput={(level) => move(at, level)}
                />
              {:else}<Meter small label={told(rule)} {value} text={f.number(value)} tone={levelTone(value)} />{/if}
            {/each}
            <p class="t-detail muted">{m.rulesNote}</p>
            <div><Button size="small" href="#/laws/50">{m.laws}</Button></div>
          </Card>
          <Card>
            <CardTitle title={m.carbon} note={fill(m.perTonne, { value: f.money(data.price, "USD") })} />
            <p class="t-base body">
              {data.spare > 0 ? fill(m.spare, { tonnes: fill(m.tonnes, { value: f.compact(data.spare) }) }) : m.noSpare}
            </p>
            <Meter label={m.goal} value={data.goal} text={f.percent(data.goal)} tone={levelTone(data.goal)} />
            <Meter label={m.clean} value={data.clean} text={f.percent(data.clean)} tone={levelTone(data.clean)} />
            {#if data.sold}<Figure size="small" label={m.sold} value={f.money(data.sold, "USD")} />{/if}
            {#if data.mine}
              <div>
                <Button busy={horizon.busy} onclick={() => horizon.plan({ plan: "carbon", sell: !data.sells })}>
                  {data.sells ? m.stopSelling : m.sell}
                </Button>
              </div>
            {/if}
          </Card>
          <Card>
            <CardTitle title={m.waste} />
            <Meter label={m.wasteOk} value={data.waste} text={f.percent(data.waste)} tone={levelTone(data.waste)} />
            <Meter label={m.rivers} value={data.rivers} text={f.percent(data.rivers)} tone={levelTone(data.rivers)} />
            <Meter label={m.forest} value={data.kept} text={f.percent(data.kept, 1)} tone={levelTone(data.kept)} />
            {#if data.minister}
              <a href="#/ministries/10">
                <PersonRow
                  person={portrait(data.minister.person)}
                  name={data.minister.person.name}
                  role={m.minister}
                  state={`${i18n.m.cabinet.loyalty} ${data.minister.loyalty}`}
                  tone={levelTone(data.minister.loyalty)}
                />
              </a>
            {/if}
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
    flex: 47 1 0;
    min-width: 0;
  }

  .title,
  .legend {
    position: absolute;
    left: 18px;
  }

  .title {
    top: 16px;
  }

  .legend {
    bottom: 18px;
  }

  .board {
    flex: 53 1 0;
    min-width: 0;
    overflow-y: auto;
    padding: var(--space-16) var(--space-18);
    border-left: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--gap-cards);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(310px, 1fr));
    gap: var(--gap-cards);
  }

  a {
    display: block;
    color: inherit;
    text-decoration: none;
    border-radius: var(--radius-nav);
  }

  a:hover {
    background: var(--raised);
  }
</style>
