<script lang="ts">
  import { palettePreviews, type PaletteName } from "../tokens.ts";

  /** The four colours that stand for a palette. As a button, it chooses the palette. */
  let {
    palette,
    label,
    chosen,
    onchoose,
  }: { palette: PaletteName; label: string; chosen?: boolean; onchoose?: () => void } = $props();
</script>

{#snippet inside()}
  <span class="colors" aria-hidden="true">
    {#each palettePreviews[palette] as color (color)}<span style:background={color}></span>{/each}
  </span>
  <span class="t-caption">{label}</span>
{/snippet}

{#if onchoose}
  <button
    type="button"
    class="preview"
    role="radio"
    aria-checked={chosen}
    tabindex={chosen ? 0 : -1}
    onclick={onchoose}
  >
    {@render inside()}
  </button>
{:else}
  <span class="preview">{@render inside()}</span>
{/if}

<style>
  .preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-width: 0;
    color: var(--muted);
    text-align: left;
  }

  .colors {
    display: flex;
    height: 22px;
    border-radius: var(--space-6);
    overflow: hidden;
  }

  .colors span {
    flex: 1;
  }

  button {
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-field);
    background: none;
    padding: var(--space-10);
  }

  button:hover {
    border-color: var(--ink);
  }

  button[aria-checked="true"] {
    border-color: var(--you);
    box-shadow: inset 0 0 0 1px var(--you);
    color: var(--ink);
  }
</style>
