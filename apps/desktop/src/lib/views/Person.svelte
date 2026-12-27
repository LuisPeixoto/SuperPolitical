<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { BondDetails } from "../engine/story.ts";
  import { circle } from "../stores/circle.svelte.ts";
  import BondPanel from "../world/circle/BondPanel.svelte";
  import type { PersonDetails } from "../engine/types.ts";
  import Network from "../charts/Network.svelte";
  import Radar from "../charts/Radar.svelte";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { life } from "../stores/life.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ErrorState from "../ui/ErrorState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import type { Tone } from "../ui/types.ts";
  import EventList from "../world/EventList.svelte";
  import { doing, feelingTone, kinOf, sureTones } from "../world/lives.ts";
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
    void [game.month, power.changed];
    let old = false;
    void ask("person", { id: wanted })
      .then((found) => !old && ([person, problem] = [found, ""]))
      .catch((error: Error) => !old && (problem = error.message));
    return () => (old = true);
  });
  let bond = $state.raw<BondDetails | null>(null);
  $effect(() => {
    circle.follow();
    const wanted = id;
    void ask("bond", { id: wanted }).then((found) => (bond = found?.person.id === wanted ? found : null));
  });
  const shown = $derived(person?.id === id ? person : null);
  const office = $derived(shown?.office ? fill(m.office, { place: game.name(shown.office.place) }) : m.noOffice);
  const tones: Record<PersonDetails["relations"][number]["kind"], Tone> = {
    before: "warning",
    after: "warning",
    above: "party-1",
    below: "positive",
  };
  const k = $derived(i18n.m.lives.known);
  /** What each remembers of the other comes first, and then who has the offices around theirs. */
  const links = $derived.by(() => {
    if (!shown) return [];
    const felt = shown.known.around.map((one) => ({
      id: one.person.id,
      person: portrait(one.person),
      name: one.person.name,
      role: k.whys[one.why] ?? "",
      tone: feelingTone(one.feeling),
      conflict: one.feeling < -14,
    }));
    const posts = shown.relations
      .filter((one) => !felt.some((other) => other.id === one.person.id))
      .map((one) => ({
        id: one.person.id,
        person: portrait(one.person),
        name: one.person.name,
        role: fill(m.relations[one.kind], { place: one.place ? game.name(one.place) : "" }),
        tone: tones[one.kind],
        conflict: false,
      }));
    return [...felt, ...posts].slice(0, 7);
  });
  function fact({ kind, about, value }: PersonDetails["known"]["facts"][number]): string {
    if (kind === 3 && !value) return k.stays;
    return fill(k.facts[kind] ?? "", {
      goal: words.goals[value] ?? "",
      name: about?.name ?? "",
      value: format().number(value),
    });
  }
  const feeling = (value: number) => k.feelings[value > 18 ? 2 : value < -14 ? 0 : 1]!;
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
    {#if shown.known.can}
      <KeyValues
        rows={[
          ...(shown.known.feeling === null
            ? []
            : [
                {
                  label: k.feeling,
                  value: feeling(shown.known.feeling),
                  tone: feelingTone(shown.known.feeling),
                },
              ]),
          { label: k.seen, value: format().percent(shown.known.seen) },
        ]}
      />
      <div class="pair">
        <Button
          variant="primary"
          full
          busy={life.busy}
          onclick={() => life.do({ life: "meet", person: shown.id }, k.met)}
        >
          {k.meet}
        </Button>
        <Button full busy={life.busy} onclick={() => life.do({ life: "deal", person: shown.id }, k.dealt)}>
          {k.deal}
        </Button>
        <Button full busy={life.busy} onclick={() => life.do({ life: "investigate", person: shown.id }, k.looked)}>
          {k.look}
        </Button>
        <Button
          full
          busy={life.busy}
          onclick={() =>
            life.do(
              { life: "follow", person: shown.id, on: !shown.known.followed },
              shown.known.followed ? undefined : k.followed,
            )}
        >
          {shown.known.followed ? k.unfollow : k.follow}
        </Button>
      </div>
    {/if}
    {#if bond}<BondPanel {bond} />{/if}
    <div class="actions">
      {#if shown.office}
        <Button full href={address(shown.office.place)}>{m.onMap}</Button>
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
    {#if !links.length}
      <CardTitle title={m.network} />
      <p class="t-base muted">{k.noAround}</p>
    {/if}
    {#if shown.family.length}
      <CardTitle title={i18n.m.lives.family.title} />
      <ul class="kin">
        {#each shown.family as one (one.person.id)}
          <li>
            <a href="#/person/{one.person.id}">
              <PersonRow
                person={portrait(one.person)}
                name={one.person.name}
                role={fill(i18n.m.lives.family.line, { kind: kinOf(one), age: one.person.age })}
                note={doing(one)}
              />
            </a>
          </li>
        {/each}
      </ul>
    {/if}
    <CardTitle title={m.biography} note={m.biographyNote} />
    <Timeline moments={biography(shown)} label={m.biography} />
    {#if shown.life.length}
      <CardTitle title={i18n.m.place.tabs.history} />
      <EventList events={shown.life} />
    {/if}
  </div>
  <section>
    <CardTitle title={k.title} note={k.note} />
    <Rows items={shown.known.facts} padding={6}>
      {#snippet row(one)}<ItemRow title={fact(one)} tag={k.sure[one.sure]} tone={sureTones[one.sure]} />{/snippet}
    </Rows>
    <CardTitle title={m.nature} />
    <Radar
      label={m.nature}
      axes={words.nature.map((name, i) => ({ name, value: shown.traits.nature[i] ?? 0 }))}
      size={300}
    />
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

  .kin a {
    display: block;
    color: inherit;
    text-decoration: none;
    border-radius: var(--radius-nav);
  }

  .kin a:hover {
    background: var(--raised);
  }

  .plain {
    font-weight: 400;
  }

  .actions {
    margin-top: auto;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: var(--space-8);
  }

  .kin {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--space-14);
  }

  @media (max-width: 1500px) {
    aside,
    section {
      width: 300px;
    }
  }
</style>
