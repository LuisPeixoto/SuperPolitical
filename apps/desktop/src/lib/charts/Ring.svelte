<script lang="ts">
  import { tone, type Part } from "../ui/types.ts";
  import { ring } from "./geometry.ts";

  let {
    label,
    parts,
    size = 150,
    title,
    sub,
  }: { label: string; parts: readonly Part[]; size?: number; title?: string; sub?: string } = $props();
  const stroke = 20;
  const radius = $derived(size / 2 - stroke / 2 - 1);
  const round = $derived(2 * Math.PI * radius);
  const arcs = $derived(
    ring(
      parts.map((part) => part.value),
      round,
      3,
    ),
  );
</script>

<div
  style:width="{size}px"
  style:height="{size}px"
  role="img"
  aria-label="{label}: {parts.map((part) => part.label ?? part.value).join(', ')}"
>
  <svg width={size} height={size} viewBox="0 0 {size} {size}" fill="none" stroke-width={stroke}>
    {#each arcs as arc, i (i)}
      <circle
        cx={size / 2}
        cy={size / 2}
        r={radius}
        stroke={tone(parts[i]!.tone)}
        stroke-dasharray="{arc.length} {round}"
        stroke-dashoffset={-arc.offset}
        transform="rotate(-90 {size / 2} {size / 2})"
      />
    {/each}
  </svg>
  <span class="middle">
    {#if title}<strong class="t-panel-title">{title}</strong>{/if}{#if sub}<span class="t-caption muted">
        {sub}
      </span>{/if}
  </span>
</div>

<style>
  div {
    position: relative;
    flex: none;
  }

  svg {
    display: block;
  }

  .middle {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }
</style>
