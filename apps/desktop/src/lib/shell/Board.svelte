<script lang="ts">
  import type { Snippet } from "svelte";

  /** The content of a screen made of cards. It scrolls only when the window is too small for it. */
  let { children }: { children: Snippet } = $props();
</script>

<div class="board">{@render children()}</div>

<style>
  .board {
    position: relative;
    flex: 1;
    min-width: 0;
    padding: var(--page-padding);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
  }

  /* What does not fit scrolls. A card never shrinks below what is inside it. */
  .board > :global(*) {
    flex-shrink: 0;
  }
</style>
