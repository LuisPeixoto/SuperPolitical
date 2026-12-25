<script lang="ts">
  import type { Snippet } from "svelte";

  /** The surface where a subject lives. `spread` shares the free height between its parts, as the boards of the reference do. */
  let { children, spread = false, label }: { children: Snippet; spread?: boolean; label?: string } = $props();
</script>

<section class={{ spread }} aria-label={label}>{@render children()}</section>

<style>
  section {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--card-padding);
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    min-width: 0;
    min-height: 0;
  }

  .spread {
    justify-content: space-between;
    gap: var(--space-10);
  }
</style>
