<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PersonDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import Board from "../shell/Board.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import { race } from "../stores/race.svelte.ts";
  import Bars from "../world/Bars.svelte";
  import { format } from "../stores/game.svelte.ts";
  import { biography } from "../world/person.ts";
  import { address, belief, date, portrait, profession } from "../world/text.ts";

  /** The character of the player: who they are and what they lived (PER-03). */
  const m = $derived(i18n.m.profile);
  const words = $derived(i18n.m.traits);
  let me = $state.raw<PersonDetails | null>(null);
  let nobody = $state(false);

  $effect(() => {
    void game.month;
    void ask("person", { id: null })
      .then((found) => (me = found))
      .catch(() => (nobody = true));
  });
</script>

{#if nobody}
  <Board><EmptyState icon="character" title={i18n.m.person.nobody} text={i18n.m.person.nobodyText} /></Board>
{:else if !me}
  <Board><Loading lines={8} /></Board>
{:else}
  <aside>
    <Portrait person={portrait(me)} name={me.name} shape="photo" size={0} height={390} />
    <div>
      <h1 class="t-title">{me.name}</h1>
      <p class="t-lead muted plain">{fill(m.of, { age: me.age, profession: profession(me, me.traits) })}</p>
    </div>
    <KeyValues
      rows={[
        { label: i18n.m.person.degree, value: words.degrees[me.traits.degree] ?? "" },
        ...(me.home ? [{ label: m.home, value: me.home.name }] : []),
        { label: m.nationality, value: game.name(me.country) },
        ...(me.alive ? [{ label: m.alive, value: m.living, tone: "positive" as const }] : []),
      ]}
      height={48}
    />
    {#if me.home}<div class="actions"><Button full href={address(me.home)}>{m.city}</Button></div>{/if}
  </aside>
  <Board>
    {#if me.death !== null}<p class="t-lead">{fill(m.dead, { date: date(me.death), age: me.age })}</p>{/if}
    <div class="grid">
      <Card>
        <CardTitle title={i18n.m.person.skills} />
        {#each words.skills as label, i (i)}<Meter {label} value={me.traits.skills[i] ?? 0} />{/each}
      </Card>
      <Card>
        <CardTitle title={i18n.m.person.nature} />
        {#each words.nature as label, i (i)}<Meter {label} value={me.traits.nature[i] ?? 0} tone="party-1" />{/each}
      </Card>
      <Card>
        <CardTitle title={m.beliefs} />
        <KeyValues rows={words.beliefs.map((label, i) => ({ label, value: belief(i, me!.traits.beliefs[i] ?? 50) }))} />
        <CardTitle title={m.goals} />
        <ul>
          {#each me.traits.goals as goal (goal)}<li class="t-row">{words.goals[goal]}</li>{/each}
        </ul>
      </Card>
    </div>
    {#if race.career}
      {const f = $derived(format())}
      {const career = $derived(race.career)}
      <div class="grid">
        <Card>
          <CardTitle title={i18n.m.votes.career.where} />
          <Bars
            tone="you"
            most={100}
            rows={[
              { label: career.home.name, value: career.town, text: f.number(career.town) },
              ...career.regions
                .slice(0, 5)
                .map((one) => ({ label: game.name(one.place), value: one.known, text: f.number(one.known) })),
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={i18n.m.votes.career.who} />
          <KeyValues
            rows={career.opinion.map((points, crowd) => ({
              label: i18n.m.lists.groups[crowd]!,
              value: f.signed(points, 0),
              tone: points > 3 ? "positive" : points < -3 ? "critical" : "muted",
            }))}
          />
          <Button href="#/career">{i18n.m.votes.race.nav.career}</Button>
        </Card>
      </div>
    {/if}
    <Card>
      <CardTitle title={m.story} note={m.storyNote} />
      <Timeline moments={biography(me)} label={m.story} />
    </Card>
    <p class="t-base muted">{m.pending}</p>
  </Board>
{/if}

<style>
  aside {
    width: 430px;
    flex: none;
    padding: var(--space-18) var(--space-20);
    border-right: 1px solid var(--line);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  .plain {
    font-weight: 400;
  }

  .actions {
    margin-top: auto;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  li {
    border-top: 1px solid var(--line);
    padding: var(--space-10) 0;
  }

  @media (max-width: 1500px) {
    aside {
      width: 320px;
    }
  }
</style>
