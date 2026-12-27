<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  /** A list with a thin line above each item, which shares the free height between them. */
  let {
    items,
    row,
    padding = 10,
    label,
    tall = false,
  }: {
    items: readonly T[];
    row: Snippet<[T, number]>;
    padding?: 6 | 8 | 10 | 12;
    label?: string;
    /** For items with several lines, which may be as high as they need. */
    tall?: boolean;
  } = $props();
</script>

<ul aria-label={label}>
  {#each items as item, index (index)}
    <li class={{ tall }} style:padding="var(--space-{padding}) 0">{@render row(item, index)}</li>
  {/each}
</ul>

<style>
  ul {
    flex: 1 1 auto;
    display: flex;
    flex-direction: column;
  }

  li {
    flex: 1 1 auto;
    max-height: 112px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    border-top: 1px solid var(--line);
  }

  .tall {
    flex: none;
    max-height: none;
  }
</style>
