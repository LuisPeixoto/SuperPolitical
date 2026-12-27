<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { DoorInfo, StoryAnswers } from "../engine/story.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Bar from "../ui/Bar.svelte";
  import Panel from "../ui/Panel.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import type { Tone } from "../ui/types.ts";
  import { tone } from "../ui/types.ts";
  import Face from "../world/circle/Face.svelte";
  import { likely, roughly } from "../world/likely.svelte.ts";
  import { date } from "../world/text.ts";

  /** Who receives the player, from the city to the country, and what each way of getting there costs. */
  const m = $derived(i18n.m.circle.doors);
  let data = $state.raw<StoryAnswers["doors"]>(null);
  let chosen = $state<number | null>(null);
  $effect(() => {
    circle.follow();
    void ask("doors", {}).then((found) => (data = found));
  });

  const one = $derived(data?.doors.find((door) => door.bond.person.id === chosen) ?? data?.doors[0]);
  const best = (door: DoorInfo) => Math.max(...door.ways.map((way) => way.hope));
  const toneOf = (hope: number): Tone => (hope >= 65 ? "positive" : hope >= 40 ? "warning" : "critical");
  const named = (key: string) => data?.doors.find((door) => door.bond.key === key)?.bond.person.name ?? "";
  const wayName = (way: number) => fill(m.ways[way]!, { boss: named("boss"), donor: named("donor") });
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.sub} />
  <ul>
    {#each data?.doors ?? [] as door (door.bond.person.id)}
      <li>
        <button
          type="button"
          aria-current={door === one || undefined}
          onclick={() => (chosen = door.bond.person.id)}
          data-door={door.bond.key}
        >
          <Face bond={door.bond} />
          <span class="where">
            <span class="t-caption muted">{door.place ? game.name(door.place) : m.ranks[door.rank]}</span>
            <Bar value={roughly(best(door))} tone={toneOf(best(door))} />
          </span>
          <span class="t-lead" style:color={tone(toneOf(best(door)))}>{likely(best(door))}</span>
        </button>
      </li>
    {/each}
  </ul>
</Board>
<Panel width={440} label={m.title}>
  {#if one}
    <Face bond={one.bond} size={92} />
    {#if one.last}
      <p class="t-base last">{fill(m.states[one.last.state]!, { day: date(one.last.answer) })}</p>
    {/if}
    <div class="ways">
      {#each one.ways as way (way.way)}
        <div class="way">
          <span class="words">
            <strong class="t-lead">{wayName(way.way)}</strong>
            <span class="t-detail muted">{m.costs[way.way]}</span>
          </span>
          <span class="t-base" style:color={tone(toneOf(way.hope))}>{likely(way.hope)}</span>
          <Button
            size="small"
            busy={circle.busy}
            disabled={one.last?.state === 0}
            onclick={() => circle.do({ tale: "knock", person: one.bond.person.id, way: way.way }, m.asked)}
          >
            {m.ask}
          </Button>
        </div>
      {/each}
    </div>
    {#if one.bond.known < 3}
      <div class="look">
        <Button busy={circle.busy} onclick={() => circle.do({ tale: "look", person: one.bond.person.id })}>
          {m.look}
        </Button>
        <span class="t-detail muted">{m.lookText}</span>
      </div>
    {/if}
  {:else}
    <EmptyState title={m.pick} text={m.pickText} icon="character" />
  {/if}
</Panel>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button[type="button"] {
    width: 100%;
    display: grid;
    grid-template-columns: minmax(280px, 1.1fr) minmax(120px, 1.4fr) max-content;
    align-items: center;
    gap: var(--space-20);
    padding: var(--space-12) var(--space-16);
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  button[aria-current] {
    border-color: var(--you);
    background: var(--raised);
  }

  .where,
  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    text-align: left;
    min-width: 0;
  }

  .last {
    margin: 0;
    padding: var(--space-12) var(--space-14);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-field);
  }

  .ways {
    display: flex;
    flex-direction: column;
  }

  .way {
    display: grid;
    grid-template-columns: 1fr auto auto;
    align-items: center;
    gap: var(--space-14);
    padding: var(--space-12) 0;
    border-top: 1px solid var(--line);
  }

  .look {
    margin-top: auto;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-12);
  }

  .look > :global(button) {
    flex: none;
  }
</style>
