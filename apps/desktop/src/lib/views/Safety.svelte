<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { GovernmentDetails } from "../engine/government.ts";
  import type { EventInfo, SafetyDetails } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Table from "../ui/Table.svelte";
  import Bars from "../world/Bars.svelte";
  import CountryView from "../world/CountryView.svelte";
  import EventList from "../world/EventList.svelte";
  import OpenFigure from "../world/OpenFigure.svelte";
  import { parameterText } from "../world/power.ts";
  import RegionMap from "../world/RegionMap.svelte";
  import { people } from "../world/text.ts";

  /** Violence in each part of a country and what it comes from (SOC-09). */
  const m = $derived(i18n.m.safety);
  type Region = SafetyDetails["regions"][number];
  let events = $state.raw<EventInfo[]>([]);
  const followEvents = follow<EventInfo[]>(
    (found) => (events = found.filter((event) => event.kind === 34 || event.kind === 35)),
  );
  $effect(() => {
    void game.month;
    const id = game.subject;
    followEvents(String(id), () => ask("events", { kind: "country", id, limit: 40, only: ["society"] }));
  });
  const f = $derived(format());

  /** The rules of police, prisons and guns that are in force, and who answers for them (SOC-10). */
  let government = $state.raw<GovernmentDetails | null>(null);
  const followGovernment = follow<GovernmentDetails>(
    (found) => (government = found),
    () => (government = null),
  );
  $effect(() => {
    void [game.month, power.changed];
    const country = game.subject;
    followGovernment(String(country), () => ask("government", { country }));
  });
  const SAFETY = 3;
  const rules = $derived(
    (power.rules?.laws ?? [])
      .filter((law) => law.area === SAFETY && law.level === "nation")
      .flatMap((law) =>
        law.parameters.map((parameter, at) => ({
          label: said(parameter.name),
          value: parameterText(
            parameter,
            government?.laws.find((one) => one.law === law.number)?.values[at] ?? parameter.start,
          ),
        })),
      ),
  );
  const minister = $derived(government?.ministries.find((post) => post.body === 3));
</script>

<CountryView question="safety">
  {#snippet children(data)}
    <div class="screen">
      <RegionMap
        title={m.title}
        sub={m.sub}
        country={data.place.id}
        layer="violence"
        values={new Map(data.regions.map((one) => [one.place.id, f.number(one.homicides, one.homicides < 10 ? 1 : 0)]))}
      />
      <div class="board">
        <div class="figures">
          <Card>
            <OpenFigure name="homicides" label={m.homicides} told={data.homicides} currency="USD" opens="homicides" />
          </Card>
          <Card><Figure label={m.robbery} value={f.number(data.others.robbery)} /></Card>
          <Card><Figure label={m.online} value={f.number(data.others.online)} /></Card>
          <Card><Figure label={m.home} value={f.number(data.others.home)} /></Card>
        </div>
        <p class="t-caption muted">{m.derived}</p>
        <div class="pair">
          <Card>
            <CardTitle title={m.causes} note={m.causesNote} />
            <Bars
              tone="warning"
              rows={[...data.causes]
                .sort((a, b) => b.weight - a.weight)
                .map((one) => ({
                  label: i18n.m.lists.causes[one.cause]!,
                  value: one.weight,
                  text: f.percent(one.weight),
                  tone: one.weight > one.usual + 2 ? "critical" : "warning",
                }))}
            />
            <p class="t-caption muted">{m.income}</p>
          </Card>
          <Card>
            <CardTitle title={m.regions} />
            <Table
              label={m.regions}
              rows={data.regions}
              id={(row: Region) => String(row.place.id)}
              height={300}
              onopen={(row: Region) => (location.hash = `/region/${row.place.id}`)}
              columns={[
                {
                  key: "name",
                  label: m.region,
                  width: 46,
                  text: (row: Region) => row.place.name,
                  sort: (row: Region) => row.place.name,
                },
                {
                  key: "homicides",
                  label: i18n.m.indicator.names.homicides,
                  width: 27,
                  align: "right",
                  text: (row: Region) => f.number(row.homicides, 1),
                  sort: (row: Region) => row.homicides,
                },
                {
                  key: "gangs",
                  label: m.gangs,
                  width: 27,
                  align: "right",
                  text: (row: Region) => f.number(row.gangs),
                  sort: (row: Region) => row.gangs,
                  tone: (row: Region) => (row.gangs > 130 ? "critical" : row.gangs < 85 ? "positive" : undefined),
                },
              ]}
            />
          </Card>
        </div>
        <div class="pair">
          <Card>
            <CardTitle title={m.police} />
            <KeyValues
              rows={[
                { label: m.quality, value: f.percent(data.safety), tone: data.safety > 65 ? "positive" : "warning" },
                { label: m.solved, value: f.percent(data.others.solved) },
                { label: m.killed, value: people(data.killed), tone: "critical" },
                { label: m.spent, value: f.money(data.spent, "USD") },
              ]}
            />
          </Card>
          <Card>
            <CardTitle title={i18n.m.safetyRules.title} />
            <KeyValues
              rows={[
                ...rules,
                ...(minister
                  ? [
                      { label: i18n.m.ministries.staff, value: people(minister.staff) },
                      { label: i18n.m.ministries.record, value: f.number(minister.record) },
                    ]
                  : []),
              ]}
            />
            <Button href="#/laws/30">{i18n.m.safetyRules.open}</Button>
          </Card>
        </div>
        <div class="pair">
          <Card>
            <CardTitle title={m.news} />
            {#if events.length}<EventList events={events.slice(0, 6)} short />{:else}
              <p class="t-detail muted">{m.noNews}</p>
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

  .board {
    flex: 1;
    min-width: 0;
    padding: var(--page-padding);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: var(--space-10);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--gap-cards);
  }
</style>
