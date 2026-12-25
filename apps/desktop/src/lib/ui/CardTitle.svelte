<script lang="ts">
  import type { Snippet } from "svelte";

  /** `main`: this title is the name of the screen, for those who navigate by headings. */
  let {
    title,
    note,
    small = false,
    main = false,
    children,
  }: { title: string; note?: string; small?: boolean; main?: boolean; children?: Snippet } = $props();
</script>

<header>
  <svelte:element this={main ? "h1" : "h2"} class={small ? "t-card-title-small" : "t-card-title"}>
    {title}
  </svelte:element>
  {#if note}<span class="t-caption muted note">{note}</span>{/if}
  {@render children?.()}
</header>

<style>
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-4) var(--space-12);
  }

  .note {
    text-align: right;
  }
</style>
