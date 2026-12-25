<script lang="ts">
  import { icons } from "./icons.ts";

  /** A drawing beside a word. The word says the meaning, so the icon is silent for screen readers. */
  let { name, size = 22, current = false }: { name: string; size?: number; current?: boolean } = $props();
  const svg = $derived(
    (icons[name] ?? "").replace('fill="currentColor"', current ? 'fill="var(--you)"' : 'fill="currentColor"'),
  );
</script>

<span class="icon" style:width="{size}px" style:height="{size}px" aria-hidden="true">{@html svg}</span>

<style>
  .icon {
    display: block;
    flex: none;
  }

  .icon :global(svg) {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
