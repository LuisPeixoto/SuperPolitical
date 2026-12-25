<script lang="ts">
  import type { Snippet } from "svelte";

  /** The moment to decide. It is the only light surface of the game, so it is never missed. */
  let { title, text, actions }: { title: string; text: string; actions: Snippet } = $props();
</script>

<section>
  <h2 class="t-panel-title">{title}</h2>
  <p class="t-lead">{text}</p>
  <div class="actions">{@render actions()}</div>
</section>

<style>
  section {
    --line-strong: var(--bg);
    --raised: color-mix(in srgb, currentColor 12%, transparent);
    background: var(--ink);
    color: var(--bg);
    border-radius: var(--radius-figure);
    padding: var(--space-20) var(--space-26);
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  p {
    font-weight: 400;
    line-height: 1.45;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .actions :global(.button.secondary) {
    color: var(--bg);
  }

  .actions :global(.button.secondary:hover) {
    border-color: var(--bg);
  }

  .actions :global(.button.primary) {
    background: var(--bg);
    border-color: var(--bg);
    color: var(--ink);
  }
</style>
