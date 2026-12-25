<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";

  /** The stages of a process: done, the one happening now, and the ones to come. */
  let { steps, current, label }: { steps: readonly string[]; current: number; label: string } = $props();
</script>

<ol aria-label={label}>
  {#each steps as step, i (step)}
    <li class={{ done: i < current, now: i === current }} aria-current={i === current ? "step" : undefined}>
      <span class="bar" aria-hidden="true"></span>
      <span class="t-caption" title={step}>
        {step}{#if i === current}<span class="hidden-text"> ({i18n.m.ui.current})</span>{/if}
      </span>
    </li>
  {/each}
</ol>

<style>
  ol {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(0, 1fr);
    gap: var(--space-8);
  }

  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    color: var(--muted);
    min-width: 0;
  }

  .t-caption {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .bar {
    height: 8px;
    border-radius: var(--radius-pill);
    background: var(--raised);
  }

  .done,
  .now {
    color: var(--ink);
  }

  .done .bar {
    background: var(--positive);
  }

  .now .bar {
    background: var(--you);
  }
</style>
