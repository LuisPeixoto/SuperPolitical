<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PersonDetails } from "../engine/types.ts";
  import Network from "../charts/Network.svelte";
  import Radar from "../charts/Radar.svelte";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ErrorState from "../ui/ErrorState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import type { Tone } from "../ui/types.ts";
  import EventList from "../world/EventList.svelte";
  import { biography } from "../world/person.ts";
  import { address, belief, date, portrait, profession } from "../world/text.ts";

  /** Who a person is, whom they know and what they lived (PER-02). */
  let { id }: { id: number } = $props();
  const m = $derived(i18n.m.person);
  const words = $derived(i18n.m.traits);
  let person = $state.raw<PersonDetails | null>(null);
  let problem = $state("");

  $effect(() => {
    const wanted = id;
    void game.month;
    let old = false;
    void ask("person", { id: wanted })
      .then((found) => !old && ([person, problem] = [found, ""]))
      .catch((error: Error) => !old && (problem = error.message));
    return () => (old = true);
  });
  const shown = $derived(person?.id === id ? person : null);
  const office = $derived(shown?.office ? fill(m.office, { place: game.name(shown.office.place) }) : m.noOffice);
  const tones: Record<PersonDetails["relations"][number]["kind"], Tone> = {
    before: "warning",
    after: "warning",
    above: "party-1",
    below: "positive",
  };
  const links = $derived(
    (shown?.relations ?? []).map((one) => ({
      person: portrait(one.person),
      name: one.person.name,
      role: fill(m.relations[one.kind], { place: one.place ? game.name(one.place) : "" }),
      tone: tones[one.kind],
    })),
  );
</script>

{#if problem}
  <div class="alone"><ErrorState title={m.title} text={problem} /></div>
{:else if !shown}
  <div class="alone"><Loading lines={8} /></div>
{:else}
  <aside>
    <Portrait person={portrait(shown)} name={shown.name} shape="photo" size={0} height={340} />
    <div>
      <h1 class="t-title">{shown.name}</h1>
      <p class="t-lead muted plain">
        {shown.death === null ? office : fill(m.dead, { date: date(shown.death), age: shown.age })}
      </p>
    </div>
    <KeyValues
      rows={[
        { label: m.age, value: format().plural(i18n.m.character.years, shown.age) },
        { label: m.country, value: game.name(shown.country) },
        { label: m.profession, value: profession(shown, shown.traits) },
        { label: m.degree, value: words.degrees[shown.traits.degree] ?? "" },
        ...(shown.office ? [{ label: m.since, value: date(shown.office.since) }] : []),
      ]}
    />
    <p class="t-caption muted">{m.pending}</p>
    <div class="actions">
      {#if shown.office}
        <Button variant="primary" full href={address(shown.office.place)}>{m.onMap}</Button>
      {:else}
        <Button full href={address(shown.country)}>{game.name(shown.country)}</Button>
      {/if}
    </div>
  </aside>
  <div class="middle">
    {#if links.length}
      <CardTitle title={m.network} />
      <Network
        label={m.network}
        center={{ person: portrait(shown), name: shown.name, role: office, tone: "party-1" }}
        {links}
        height={460}
      />
    {/if}
    <CardTitle title={m.biography} note={m.biographyNote} />
    <Timeline moments={biography(shown)} label={m.biography} />
    {#if shown.life.length}
      <CardTitle title={i18n.m.place.tabs.history} />
      <EventList events={shown.life} />
    {/if}
  </div>
  <section>
    <CardTitle title={m.nature} />
    <Radar
      label={m.nature}
      axes={words.nature.map((name, i) => ({ name, value: shown.traits.nature[i] ?? 0 }))}
      size={300}
    />
    <CardTitle title={m.wants} />
    <ol>
      {#each shown.traits.goals as goal (goal)}<li class="t-row">{words.goals[goal]}</li>{/each}
    </ol>
    <CardTitle title={m.ideology} />
    <KeyValues rows={words.beliefs.map((label, i) => ({ label, value: belief(i, shown.traits.beliefs[i] ?? 50) }))} />
    <CardTitle title={m.skills} />
    {#each words.skills as label, i (i)}<Meter
        small
        {label}
        value={shown.traits.skills[i] ?? 0}
        tone="party-1"
      />{/each}
  </section>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  aside,
  section,
  .middle {
    padding: var(--space-18) var(--space-20);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  aside > :global(*),
  section > :global(*),
  .middle > :global(*) {
    flex: none;
  }

  aside {
    width: 400px;
    flex: none;
    border-right: 1px solid var(--line);
  }

  .middle {
    flex: 1;
    min-width: 0;
  }

  section {
    width: 400px;
    flex: none;
    border-left: 1px solid var(--line);
  }

  .plain {
    font-weight: 400;
  }

  .actions {
    margin-top: auto;
  }

  li {
    border-top: 1px solid var(--line);
    padding: var(--space-10) 0;
  }

  @media (max-width: 1500px) {
    aside,
    section {
      width: 300px;
    }
  }
</style>
