<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  /** A list with a thin line above each item, which shares the free height between them. */
  let {
    items,
    row,
    padding = 10,
    label,
  }: { items: readonly T[]; row: Snippet<[T, number]>; padding?: 6 | 8 | 10 | 12; label?: string } = $props();
</script>

<ul aria-label={label}>
  {#each items as item, index (index)}
    <li style:padding="var(--space-{padding}) 0">{@render row(item, index)}</li>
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
</style>
