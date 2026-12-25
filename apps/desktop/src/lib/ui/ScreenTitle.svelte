<script lang="ts">
  import type { Snippet } from "svelte";

  /** The name of the screen, one line that explains it, and at the right its figures or actions. */
  let { title, sub, children }: { title: string; sub?: string; children?: Snippet } = $props();
</script>

<header>
  <div class="words">
    <h1 class="t-title">{title}</h1>
    {#if sub}<p class="t-base muted">{sub}</p>{/if}
  </div>
  {#if children}<div class="side">{@render children()}</div>{/if}
</header>

<style>
  header {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: var(--space-10) var(--space-20);
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }

  .side {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-8);
  }
</style>
