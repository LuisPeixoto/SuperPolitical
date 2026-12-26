<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PastDay, ScenarioRow } from "../engine/expansion.ts";
  import type { FoundPlace } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { draft } from "../stores/draft.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ChoiceCard from "../ui/ChoiceCard.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Panel from "../ui/Panel.svelte";
  import Select from "../ui/Select.svelte";
  import Switch from "../ui/Switch.svelte";
  import TextField from "../ui/TextField.svelte";
  import Heading from "../world/Heading.svelte";
  import { people } from "../world/text.ts";
  import TownSearch from "../world/TownSearch.svelte";

  /** How and where to begin. Only the ways to play that exist are offered. */
  const m = $derived(i18n.m.newGame);
  const modes = $derived(i18n.m.modes);
  const pt = $derived(i18n.language === "pt-BR");
  let place = $state.raw<FoundPlace | null>(null);
  const starts = [
    [2026, 0],
    [2026, 6],
    [2027, 0],
  ].map(([year, month]) => Date.UTC(year!, month!, 1) / 864e5);
  const career = $derived(draft.mode === "career");
  const w = $derived(i18n.m.expansion.modes);
  let days = $state.raw<PastDay[]>([]);
  let scenes = $state.raw<ScenarioRow[]>([]);
  void ask("pastDays", {}).then((found) => (days = found));
  void ask("scenarios", {}).then((found) => (scenes = found.all.filter((one) => !one.problem)));
  const day = $derived(days.find((one) => one.id === draft.base));
  /** Another day also changes how old somebody born on a day is, so the start goes with it. */
  function goTo(base: string | null, scenario: string | null) {
    [draft.base, draft.scenario] = [base, scenario];
    draft.start =
      days.find((one) => one.id === base)?.start ?? scenes.find((one) => one.id === scenario)?.start ?? starts[0]!;
  }
  const ready = $derived(draft.seed.trim() !== "" && (!career || draft.town !== null));

  // Coming back from the next step, the city is still the chosen one.
  $effect(() => {
    if (draft.town === null || place?.id === draft.town) return;
    const id = draft.town;
    void ask("town", { id }).then((found) => (place = found));
  });
  function choose(found: FoundPlace) {
    place = found;
    draft.townName = found.name;
    // Another country gives other names and faces.
    if (draft.country !== found.country) draft.traits = null;
    [draft.town, draft.country] = [found.id, found.country ?? null];
  }
</script>

<div class="page">
  <Heading title={m.title} sub={m.sub} />
  <main>
    <div class="choices">
      <h2 class="t-panel-title">{m.mode}</h2>
      <div class="modes">
        <ChoiceCard
          icon="character"
          title={modes.career}
          text={modes.careerText}
          selected={career && draft.office === null}
          onclick={() => ([draft.mode, draft.office] = ["career", null])}
        />
        <ChoiceCard
          icon="government"
          title={i18n.m.votes.mode.title}
          text={i18n.m.votes.mode.text}
          selected={career && draft.office === "head"}
          onclick={() => {
            // Whoever governs a country is old enough for it.
            [draft.mode, draft.office, draft.age] = ["career", "head", Math.max(draft.age, 45)];
          }}
        />
        {#each ["business", "diplomat"] as const as way (way)}
          <ChoiceCard
            icon={way === "business" ? "business" : "diplomacy"}
            title={i18n.m.horizon.modes[way]}
            text={i18n.m.horizon.modes[`${way}Text`]}
            selected={career && draft.office === way}
            onclick={() => ([draft.mode, draft.office, draft.age] = ["career", way, Math.max(draft.age, 32)])}
          />
        {/each}
        <ChoiceCard
          icon="world"
          title={modes.observer}
          text={modes.observerText}
          selected={draft.mode === "observer"}
          onclick={() => (draft.mode = "observer")}
        />
        <ChoiceCard
          icon="settings"
          title={i18n.m.lives.free.mode}
          text={i18n.m.lives.free.modeText}
          selected={draft.mode === "sandbox"}
          onclick={() => (draft.mode = "sandbox")}
        />
        <ChoiceCard
          icon="news"
          title={w.past}
          text={w.pastText}
          selected={draft.base !== null}
          onclick={() => (draft.base === null ? goTo("1989", null) : goTo(null, null))}
        />
        <ChoiceCard
          icon="works"
          title={w.scenario}
          text={scenes.length ? w.scenarioText : w.noScenario}
          selected={draft.scenario !== null}
          onclick={() => {
            if (!scenes.length) location.hash = "/scenarios";
            else goTo(null, draft.scenario === null ? scenes[0]!.id : null);
          }}
        />
        <ChoiceCard
          icon="population"
          title={w.shared}
          text={w.sharedText}
          selected={false}
          onclick={() => (location.hash = "/shared")}
        />
      </div>
      <div class="cards">
        <Card>
          <CardTitle title={m.world} />
          {#if draft.base !== null}
            <Select
              label={m.start}
              options={days.map((one) => ({ value: one.id, label: `${one.id}, ${pt ? one.pt : one.en}` }))}
              value={draft.base}
              onchange={(base) => goTo(base, null)}
            />
            <p class="t-detail body">{pt ? day?.notePt : day?.noteEn} {w.borders}</p>
          {:else if draft.scenario !== null}
            <Select
              label={w.which}
              options={scenes.map((one) => ({ value: one.id, label: one.name }))}
              value={draft.scenario}
              onchange={(scene) => goTo(null, scene)}
            />
            <p class="t-detail body">{scenes.find((one) => one.id === draft.scenario)?.story}</p>
          {:else}<Select
              label={m.start}
              options={starts.map((day) => ({ value: String(day), label: format().date(asDate(day)) }))}
              value={String(draft.start)}
              onchange={(day) => (draft.start = Number(day))}
            />{/if}
          {#if draft.scenario === null}<TextField
              label={m.seed}
              bind:value={draft.seed}
              maxlength={60}
              hint={m.seedHint}
            />{/if}
          <KeyValues rows={[{ label: m.people, value: m.fictional }]} />
        </Card>
        <Card>
          <CardTitle title={m.rules} />
          {#if career}
            <Switch
              label={m.mortal}
              hint={m.mortalHint}
              checked={draft.mortal}
              onchange={(mortal) => (draft.mortal = mortal)}
            />
          {/if}
          <Switch
            label={m.forward}
            hint={m.forwardHint}
            checked={draft.forward}
            onchange={(forward) => (draft.forward = forward)}
          />
        </Card>
      </div>
    </div>
    <aside>
      <div class="stage">
        <WorldMap
          label={i18n.m.world.map}
          focus={career && draft.town !== null ? { kind: "town", id: draft.town } : null}
          mine={career ? draft.country : null}
          onpick={career
            ? (picked) => {
                if (picked.kind === "town") void ask("town", { id: picked.id }).then(choose);
              }
            : undefined}
        />
        {#if career}
          <div class="at">
            <Panel kind="float" width={380}>
              <span class="t-caption muted">{m.where}</span>
              <strong class="t-card-title">
                {place ? `${game.countryName(place.country ?? 0)}, ${place.regionName}` : m.choose}
              </strong>
              <TownSearch label={m.find} onpick={choose} />
            </Panel>
          </div>
        {/if}
      </div>
      <div class="below">
        {#if !career}
          {const free = $derived(draft.mode === "sandbox")}
          <strong class="t-title-side">{free ? i18n.m.lives.free.title : m.watching}</strong>
          <p class="t-lead body">{free ? i18n.m.lives.free.sub : m.watchingText}</p>
        {:else if place}
          <strong class="t-title-side">{place.name}</strong>
          <KeyValues
            rows={[
              { label: m.population, value: people(place.people) },
              { label: m.region, value: place.regionName ?? "" },
            ]}
          />
        {:else}
          <strong class="t-title-side">{m.choose}</strong>
        {/if}
        <div class="actions">
          <Button size="large" href="#/">{m.back}</Button>
          <Button
            variant="primary"
            size="large"
            full
            disabled={!ready}
            href={career ? "#/new/character" : "#/creating"}
          >
            {career ? m.character : m.begin}
          </Button>
        </div>
      </div>
    </aside>
  </main>
</div>

<style>
  .page {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  main {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  .choices {
    flex: 62 1 0;
    min-width: 0;
    padding: var(--space-26) var(--space-26) var(--space-26) var(--space-40);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .modes,
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  aside {
    flex: 38 1 0;
    min-width: 480px;
    border-left: 1px solid var(--line);
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .at {
    position: absolute;
    left: 20px;
    top: 18px;
  }

  .below {
    flex: none;
    min-height: 260px;
    background: var(--panel);
    border-top: 1px solid var(--line);
    padding: var(--space-20) var(--space-26);
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  p {
    font-weight: 400;
  }

  .actions {
    margin-top: auto;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-10);
  }
</style>
