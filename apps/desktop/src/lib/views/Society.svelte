<script lang="ts">
  import BarChart from "../charts/BarChart.svelte";
  import { ask } from "../engine/client.ts";
  import type { ElectorateDetails } from "../engine/elections.ts";
  import { follow } from "../engine/follow.ts";
  import type { EventInfo, IndicatorName, LayerName, SocialIndicator, SocietyDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Meter from "../ui/Meter.svelte";
  import type { Tone } from "../ui/types.ts";
  import CountryView from "../world/CountryView.svelte";
  import EventList from "../world/EventList.svelte";
  import OpenFigure from "../world/OpenFigure.svelte";
  import RegionMap from "../world/RegionMap.svelte";

  /** How people live in each part of a country, and what each group thinks of its government (SOC-02, SOC-04, SOC-13). */
  const m = $derived(i18n.m.society);
  const lists = $derived(i18n.m.lists);
  const layers = ["social", "economy", "poverty", "inequality", "housing", "mood"] as const;
  let layer = $state<(typeof layers)[number]>("social");
  let events = $state.raw<EventInfo[]>([]);
  const followEvents = follow<EventInfo[]>((found) => (events = found));
  $effect(() => {
    void game.month;
    const id = game.subject;
    followEvents(String(id), () => ask("events", { kind: "country", id, limit: 5, only: ["society"] }));
  });
  /** How many of each group would go to vote today (SOC-12). */
  let voters = $state.raw<ElectorateDetails["turnout"]>([]);
  const followVoters = follow<ElectorateDetails>(
    (found) => (voters = found.turnout),
    () => (voters = []),
  );
  $effect(() => {
    void game.month;
    const country = game.subject;
    followVoters(String(country), () => ask("electorate", { country, by: "work" }));
  });
  const names: { name: SocialIndicator; opens?: IndicatorName }[] = [
    { name: "people", opens: "people" },
    { name: "life", opens: "life" },
    { name: "poverty", opens: "poverty" },
    { name: "inequality", opens: "inequality" },
    { name: "births", opens: "people" },
    { name: "deaths", opens: "people" },
    { name: "migration", opens: "people" },
    { name: "babies", opens: "babies" },
    { name: "idle", opens: "idle" },
    { name: "hunger", opens: "hunger" },
    { name: "literacy", opens: "literacy" },
    { name: "schooling", opens: "schooling" },
    { name: "sanitation", opens: "sanitation" },
    { name: "health", opens: "health" },
    { name: "development", opens: "development" },
    { name: "mobility" },
  ];
  const f = $derived(format());
  const value = (one: SocietyDetails["regions"][number]) => {
    switch (layer) {
      case "social":
        return f.number(one.social.development / 1000, 2);
      case "poverty":
        return f.percent(one.social.poverty);
      case "inequality":
        return f.number(one.social.inequality / 100, 2);
      case "housing":
        return f.number(one.social.offers[7]!);
      case "mood":
        return f.number(one.social.content);
      case "economy":
        return "";
    }
  };
  const feeling = (mood: number): Tone => (mood >= 50 ? "positive" : mood >= 38 ? "warning" : "critical");
  const told = (mood: number, change: number) =>
    fill(change > 1.2 ? m.rising : change < -1.2 ? m.falling : m.steady, { value: f.number(mood) });
</script>

<CountryView question="society">
  {#snippet children(data)}
    {const adults = $derived(data.ages.reduce((a, b) => a + b, 0))}
    <div class="screen">
      <RegionMap
        title={m.title}
        sub={i18n.m.world.legend[layer]}
        country={data.place.id}
        {layer}
        values={new Map(data.regions.map((one) => [one.place.id, value(one)]))}
        options={layers.map((one) => ({ value: one, label: m.layers[one] }))}
        choose={m.show}
        onchange={(one: LayerName) => (layer = one as typeof layer)}
      />
      <div class="board">
        <div class="figures">
          {#each names as { name, opens } (name)}
            <Card>
              <OpenFigure
                {name}
                label={m.names[name]}
                told={data.indicators[name]}
                currency="USD"
                {opens}
                size="small"
              />
            </Card>
          {/each}
        </div>
        <div class="pair">
          <Card>
            <CardTitle title={m.ages} />
            <BarChart
              label={m.ages}
              height={210}
              bars={data.ages.map((count, at) => ({
                name: i18n.m.place.agesAre[at]!,
                value: count,
                text: f.percent((count * 100) / Math.max(1, adults)),
                tone: at === 0 || at === 4 ? "party-2" : "party-1",
              }))}
            />
            <CardTitle title={m.incomes} small />
            {#each data.incomes as count, at (at)}
              <Meter
                small
                label={i18n.m.place.incomesAre[at]!}
                value={(count * 100) / Math.max(1, adults)}
                text={f.percent((count * 100) / Math.max(1, adults), 1)}
                tone={(["critical", "warning", "positive"] as const)[at]}
              />
            {/each}
          </Card>
          <Card spread>
            <CardTitle title={m.mood} note={m.moodNote} />
            {#each data.groups as one (one.group)}
              <Meter
                label={lists.groups[one.group]!}
                value={one.mood}
                text={told(one.mood, one.change)}
                tone={feeling(one.mood)}
              />
            {/each}
          </Card>
        </div>
        <div class="pair">
          <Card>
            <CardTitle title={m.streets} />
            <p class="t-base body">
              {#if data.protest}{fill(f.plural(m.protesting, data.protest), { why: lists.worst[data.worst]! })}{:else}
                {fill(m.calm, { why: lists.worst[data.worst]! })}
              {/if}
            </p>
            {#if events.length}<EventList {events} short />{/if}
          </Card>
          <Card spread>
            <CardTitle title={m.climate} />
            <Meter
              label={m.approval}
              value={data.approval}
              text={f.percent(data.approval)}
              tone={feeling(data.approval)}
            />
            <Meter label={m.trust} value={data.trust} text={f.percent(data.trust)} tone={feeling(data.trust)} />
            <Meter
              label={m.divided}
              value={data.divided}
              text={f.percent(data.divided)}
              tone={data.divided > 30 ? "critical" : "warning"}
            />
            {#if voters.length}
              <CardTitle title={i18n.m.votes.voice.turnout} note={i18n.m.votes.voice.note} small />
              {#each voters as one (one.crowd)}
                <Meter small label={lists.groups[one.crowd]!} value={one.turnout} text={f.percent(one.turnout)} />
              {/each}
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
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: var(--space-8);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }
</style>
