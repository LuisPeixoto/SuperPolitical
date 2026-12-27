<script lang="ts">
  import type { MatterInfo } from "../../engine/story.ts";
  import { fill, i18n } from "../../i18n/index.svelte.ts";
  import { circle } from "../../stores/circle.svelte.ts";
  import { format } from "../../stores/game.svelte.ts";
  import { inWords } from "../../stores/story.svelte.ts";
  import Button from "../../ui/Button.svelte";
  import Portrait from "../../ui/Portrait.svelte";
  import { tone } from "../../ui/types.ts";
  import { portrait } from "../text.ts";

  /** Something that goes on: its steps, who holds the paper and what can be done when it stops. */
  let { matter, short = false, over = false }: { matter: MatterInfo; short?: boolean; over?: boolean } = $props();
  const m = $derived(i18n.m.circle.matters);
  const stopped = $derived(matter.still > 0);
</script>

<article data-matter={matter.goal.id}>
  <Portrait
    person={portrait(matter.keeper)}
    name={matter.keeper.name}
    size={48}
    ring={stopped ? "critical" : undefined}
    silent
  />
  <div class="body">
    <span class="head">
      <strong class="t-lead">{inWords(matter.goal.title)}</strong>
      <span class="t-detail muted">{inWords(matter.path)}</span>
    </span>
    <ol>
      {#each matter.steps as step, k (k)}
        <li class={["t-detail", { done: k < matter.step, now: k === matter.step, stopped }]}>
          <span>{inWords(step)}</span>
        </li>
      {/each}
    </ol>
    <span class="t-detail" style:color={tone(stopped ? "critical" : "muted")}>
      {stopped
        ? fill(format().plural(m.still, matter.still), { name: matter.keeper.name })
        : fill(m.with, { name: matter.keeper.name })}
    </span>
  </div>
  {#if !short && !over}
    <div class="acts">
      {#each [0, 1, 2].filter((how) => how !== 2 || matter.owes) as how (how)}
        <Button
          size="small"
          busy={circle.busy}
          title={m.pushes[how]}
          onclick={() => circle.do({ tale: "push", goal: matter.goal.id, how })}
        >
          {m.push[how]}
        </Button>
      {/each}
      <Button size="small" variant="quiet" onclick={() => circle.do({ tale: "drop", goal: matter.goal.id })}>
        {m.drop}
      </Button>
    </div>
  {/if}
</article>

<style>
  article {
    display: flex;
    align-items: center;
    gap: var(--space-14);
    padding: var(--space-12) 0;
    border-top: 1px solid var(--line);
  }

  .body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .head {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 0 var(--space-10);
  }

  ol {
    display: flex;
    gap: var(--space-6);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    flex: 1;
    min-width: 0;
    padding-top: var(--space-6);
    border-top: 4px solid var(--raised);
    color: var(--muted);
  }

  li span {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .done {
    border-color: var(--positive);
  }

  .now {
    border-color: var(--you);
    color: var(--ink);
  }

  .now.stopped {
    border-color: var(--critical);
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-6);
  }
</style>
