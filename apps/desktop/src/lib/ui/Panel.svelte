<script lang="ts">
  import type { Snippet } from "svelte";

  /** `side`: a column beside the content. `float`: information over a map. */
  let {
    children,
    kind = "side",
    edge = "left",
    width,
    label,
  }: { children: Snippet; kind?: "side" | "float"; edge?: "left" | "right"; width?: number; label?: string } = $props();
</script>

{#if kind === "side"}
  <aside class="side {edge}" style:width={width ? `${width}px` : undefined} aria-label={label}>
    {@render children()}
  </aside>
{:else}
  <div class="float" style:width={width ? `${width}px` : undefined}>{@render children()}</div>
{/if}

<style>
  .side {
    position: relative;
    flex: none;
    background: var(--panel);
    padding: var(--space-18) var(--space-20);
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
    min-height: 0;
    overflow-y: auto;
  }

  .left {
    border-left: 1px solid var(--line);
  }

  .right {
    border-right: 1px solid var(--line);
  }

  .float {
    background: var(--overlay);
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
    padding: var(--space-12) var(--space-16);
  }
</style>
