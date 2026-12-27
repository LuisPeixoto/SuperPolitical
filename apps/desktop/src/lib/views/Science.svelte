<script lang="ts">
  import TechTree from "../charts/TechTree.svelte";
  import type { ScienceDetails, TechnologyInfo } from "../engine/horizon.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Meter from "../ui/Meter.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import Figures from "../world/Figures.svelte";
  import { noted, technology, told } from "../world/horizon.ts";
  import { date, people } from "../world/text.ts";

  /** What a country can make, what it is learning, and what that does to work (MUN-07, SOC-15). */
  const m = $derived(i18n.m.horizon.science);
  const f = $derived(format());
  let chosen = $state<number | null>(null);
  const tones: Record<TechnologyInfo["state"], Tone> = { done: "positive", open: "warning", closed: "undecided" };
  const label = (one: TechnologyInfo) =>
    one.state === "open" ? fill(m.states.open, { level: f.percent(one.level) }) : m.states[one.state];
  /** The tree in its three columns, each one from the top. */
  function nodes(data: ScienceDetails) {
    const rows = [0, 0, 0];
    return data.technologies.flatMap((one) => {
      const rule = technology(one.at);
      if (!rule) return [];
      const row = rows[rule.column]!++;
      return [
        {
          id: rule.id,
          column: rule.column,
          row,
          title: told(rule),
          text: label(one),
          tone: one.pushed ? ("you" as Tone) : one.state === "closed" ? ("muted" as Tone) : tones[one.state],
          done: one.state === "done",
          needs: rule.needs,
        },
      ];
    });
  }
  const names = (ids: readonly string[]) =>
    ids.map((id) => told(horizon.rules?.progress.technologies.find((one) => one.id === id))).join(", ");
  /** What changes work now: what arrived, and what is close. */
  const changes = (data: ScienceDetails) =>
    data.technologies
      .filter((one) => one.jobs > 0 && (one.state === "done" || one.level > 45))
      .sort((a, b) => b.level - a.level || b.jobs - a.jobs)
      .slice(0, 4);
  let later: ReturnType<typeof setTimeout> | undefined;
  let moved = $state<Record<string, number>>({});
  function move(name: "invest" | "grants" | "technical", value: number) {
    moved = { ...moved, [name]: value };
    clearTimeout(later);
    later = setTimeout(async () => {
      await horizon.plan(
        name === "invest" ? { plan: "invest", share: Math.round(value * 10_000) } : { plan: name, level: value },
      );
      moved = {};
    }, 450);
  }
</script>

<CountryView question="science">
  {#snippet children(data)}
    {const one = $derived(
      data.technologies.find((other) => other.at === chosen) ??
        data.technologies.find((other) => other.pushed) ??
        data.technologies.find((other) => other.state === "open") ??
        data.technologies[0]!,
    )}
    {const rule = $derived(technology(one.at))}
    <Board>
      <ScreenTitle title={m.title} sub={fill(m.sub, { place: game.name(data.place) })}>
        <Figures>
          <Figure
            label={m.invest}
            value={fill(m.ofProduct, { value: f.percent(data.invest, 1) })}
            change={fill(m.average, { value: f.percent(data.average, 1) })}
          />
          <Figure label={m.people} value={people(data.people)} />
          <Figure
            label={m.patents}
            value={f.compact(data.patents)}
            change={data.patentsBefore
              ? `${f.signed(((data.patents - data.patentsBefore) * 100) / data.patentsBefore)}%`
              : undefined}
            changeTone={data.patents >= data.patentsBefore ? "positive" : "critical"}
          />
          <Figure label={m.rank} value={fill(m.place, { rank: data.rank })} />
        </Figures>
        <CountryPicker />
      </ScreenTitle>
      <div class="top">
        <Card>
          <CardTitle title={m.paths}>
            <Legend
              items={m.legend.map((text, at) => ({
                label: text,
                tone: (["positive", "warning", "undecided"] as const)[at]!,
              }))}
            />
          </CardTitle>
          <div class="tree"><TechTree label={m.paths} nodes={nodes(data)} /></div>
        </Card>
        <div class="side">
          <Card>
            <CardTitle title={told(rule)}><Tag text={label(one)} tone={tones[one.state]} /></CardTitle>
            <Select
              label={m.paths}
              hideLabel
              options={data.technologies.map((other) => ({
                value: String(other.at),
                label: told(technology(other.at)),
              }))}
              value={String(one.at)}
              onchange={(value) => (chosen = Number(value))}
            />
            <p class="t-base body">{noted(rule)}</p>
            <KeyValues
              height={38}
              rows={[
                ...(one.state === "open"
                  ? [{ label: m.ready, value: one.months > 400 ? m.noTime : f.plural(m.months, one.months) }]
                  : []),
                { label: m.gain, value: fill(m.gainOf, { value: f.percent(one.gain, 2) }), tone: "positive" },
                { label: m.jobs, value: one.jobs ? f.compact(one.jobs) : m.noJobs, tone: one.jobs ? "warning" : "ink" },
                { label: m.known, value: f.number(one.known) },
                one.first
                  ? { label: m.first, value: `${game.name(one.first.place)}, ${date(one.first.day)}` }
                  : { label: m.rivals, value: one.rivals.map((other) => game.name(other)).join(", ") || m.noRivals },
              ]}
            />
            {#if one.state === "closed"}<p class="t-detail warn">
                {fill(m.needs, { names: names(rule?.needs ?? []) })}
              </p>{/if}
            {#if data.mine && one.state === "open"}
              <Button
                variant={one.pushed ? "secondary" : "primary"}
                busy={horizon.busy}
                onclick={() =>
                  horizon.plan(
                    { plan: "push", technology: one.at, on: !one.pushed },
                    one.pushed ? undefined : m.pushed,
                  )}
              >
                {one.pushed ? m.unpush : m.push}
              </Button>
              <p class="t-caption muted">{m.pushNote}</p>
            {/if}
          </Card>
          <Card>
            <CardTitle title={m.drain} note={fill(m.left, { count: people(data.left) })} />
            {#each data.went.slice(0, 3) as to (to.place.id)}
              <Meter
                small
                label={fill(m.to, { place: game.name(to.place) })}
                value={to.share}
                text={f.percent(to.share)}
                tone="critical"
              />
            {/each}
            {#if data.mine}
              <div>
                <Button
                  busy={horizon.busy}
                  onclick={() => horizon.plan({ plan: "back", on: !data.back }, data.back ? undefined : m.backDone)}
                >
                  {data.back ? m.stopBack : m.back}
                </Button>
              </div>
            {/if}
          </Card>
        </div>
      </div>
      <div class="three">
        <Card>
          <CardTitle title={m.centres} />
          <Table
            label={m.centres}
            rows={data.centres}
            id={(row) => String(row.region.id)}
            rowHeight={42}
            columns={[
              {
                key: "centre",
                label: m.centre,
                width: 54,
                text: (row) => fill(m.centreOf, { region: row.region.name }),
              },
              { key: "area", label: m.area, width: 28, text: (row) => told(horizon.rules?.progress.areas[row.area]) },
              { key: "strength", label: m.strength, width: 18, align: "right", text: (row) => f.number(row.strength) },
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={m.changes} />
          <Rows items={changes(data)} padding={10}>
            {#snippet row(other)}
              {const state = $derived(other.state === "done" ? 2 : other.jobs > 50_000 ? 0 : 1)}
              <ItemRow
                title={told(technology(other.at))}
                text={fill(m.changeText, {
                  jobs: f.compact(other.jobs),
                  sector: i18n.m.lists.sectors[technology(other.at)?.sector ?? 0]!.toLocaleLowerCase(),
                })}
                tag={m.changeStates[state]}
                tone={(["critical", "warning", "positive"] as const)[state]}
              />
            {/snippet}
          </Rows>
        </Card>
        <Card>
          {#if data.mine}
            <CardTitle title={m.decide} />
            <Slider
              label={m.investing}
              value={moved.invest ?? data.invest}
              min={0.1}
              max={6}
              step={0.1}
              text={f.percent(moved.invest ?? data.invest, 1)}
              oninput={(value) => move("invest", value)}
            />
            <Slider
              label={m.grants}
              value={moved.grants ?? data.grants}
              max={600}
              step={5}
              text={fill(m.perThousand, { value: f.number(moved.grants ?? data.grants) })}
              oninput={(value) => move("grants", value)}
            />
            <Slider
              label={m.technical}
              value={moved.technical ?? data.technical}
              max={700}
              step={5}
              text={fill(m.perThousand, { value: f.number(moved.technical ?? data.technical) })}
              oninput={(value) => move("technical", value)}
            />
          {/if}
          <CardTitle title={m.race} />
          {#each data.race as other (other.place.id)}
            <Meter
              small
              label={`${game.name(other.place)}, ${fill(m.place, { rank: other.rank })}`}
              value={other.mark}
              text={f.number(other.mark)}
              tone={other.place.id === data.place.id ? "you" : "party-1"}
            />
          {/each}
        </Card>
      </div>
    </Board>
  {/snippet}
</CountryView>

<style>
  .top {
    display: grid;
    grid-template-columns: minmax(0, 62fr) minmax(0, 38fr);
    gap: var(--gap-cards);
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .tree {
    padding: 0 var(--space-10);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  .warn {
    color: var(--warning);
  }

  @media (max-width: 1200px) {
    .top {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
