<script lang="ts">
  import type { Snippet } from "svelte";
  import Card from "../ui/Card.svelte";

  /** One component in the gallery, with the name a contributor looks for in the code. */
  let { name, wide = false, children }: { name: string; wide?: boolean; children: Snippet } = $props();
</script>

<div class={{ wide }}>
  <Card>
    <h2 class="t-caption muted">{name}</h2>
    {@render children()}
  </Card>
</div>

<style>
  div {
    display: flex;
    min-width: 0;
  }

  div > :global(section) {
    flex: 1;
  }

  .wide {
    grid-column: 1 / -1;
  }
</style>
