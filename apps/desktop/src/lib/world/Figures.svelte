<script lang="ts">
  import type { Snippet } from "svelte";

  /** The numbers at the right of the title of a screen, with room between them. */
  let { children }: { children: Snippet } = $props();
</script>

<div>{@render children()}</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--space-8) var(--space-26);
    margin-right: var(--space-12);
  }

  div > :global(*) {
    flex: none;
  }
</style>
