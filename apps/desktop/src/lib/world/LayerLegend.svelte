<script lang="ts">
  import type { LayerName } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { scaleOf } from "../map/layers.ts";
  import { format } from "../stores/game.svelte.ts";

  /** What the colours of the map say. */
  let {
    layer,
    limits,
    mine = false,
  }: { layer: LayerName | null; limits: readonly number[]; mine?: boolean } = $props();
  const m = $derived(i18n.m.world);
  const text = (value: number) =>
    layer === "economy"
      ? format().compact(value)
      : layer === "social"
        ? format().number(value / 1000, 2)
        : format().number(value, layer !== "elections" && (value < 10 || isClose) ? 1 : 0);
  /** Two marks that would read the same need a digit more. */
  const isClose = $derived(limits.some((limit, at) => at > 0 && Math.round(limit) === Math.round(limits[at - 1]!)));
  const words = $derived(
    limits.length
      ? [
          ...limits.map((limit) => fill(m.upTo, { value: text(limit) })),
          fill(m.orMore, { value: text(limits.at(-1)!) }),
        ]
      : [],
  );
</script>

<div class="legend">
  <strong class="t-caption">{m.legend[layer ?? "politics"]}</strong>
  {#if layer && words.length}
    <ol>
      {#each words as word, at (at)}
        <li class="t-caption"><span style:background="var(--scale-{scaleOf(layer)}-{at + 1})"></span>{word}</li>
      {/each}
    </ol>
  {:else if mine && !layer}
    <p class="t-caption"><span class="you"></span>{m.yours}</p>
  {/if}
</div>

<style>
  .legend {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    max-width: 210px;
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }

  li,
  p {
    display: flex;
    align-items: center;
    gap: var(--space-8);
  }

  span {
    width: 14px;
    height: 14px;
    border-radius: var(--radius-pill);
    flex: none;
  }

  .you {
    background: var(--you);
  }
</style>
