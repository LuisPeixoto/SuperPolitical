<script lang="ts">
  import { tone, type Tone } from "../ui/types.ts";
  import { scale } from "./geometry.ts";

  let {
    label,
    bars,
    max,
    height = 200,
  }: {
    label: string;
    bars: readonly { name: string; value: number; text: string; tone?: Tone }[];
    max?: number;
    height?: number;
  } = $props();
  let width = $state(400);
  const step = $derived(width / Math.max(1, bars.length));
  const size = $derived(scale(0, max ?? Math.max(1, ...bars.map((bar) => bar.value)), 0, height - 46));
</script>

<div bind:clientWidth={width}>
  <svg
    {width}
    {height}
    viewBox="0 0 {width} {height}"
    role="img"
    aria-label="{label}: {bars.map((bar) => `${bar.name} ${bar.text}`).join(', ')}"
  >
    {#each bars as bar, i (bar.name)}
      <rect
        x={step * (i + 0.16)}
        y={height - 22 - size(bar.value)}
        width={step * 0.68}
        height={size(bar.value)}
        rx="5"
        fill={tone(bar.tone, "party-1")}
      />
      <text class="value" x={step * (i + 0.5)} y={height - 28 - size(bar.value)}>{bar.text}</text>
      <text x={step * (i + 0.5)} y={height - 4}>{bar.name}</text>
    {/each}
  </svg>
</div>

<style>
  div {
    min-width: 0;
    width: 100%;
  }

  svg {
    display: block;
    max-width: 100%;
  }

  text {
    fill: var(--muted);
    font-size: var(--size-caption);
    text-anchor: middle;
  }

  .value {
    fill: var(--ink);
    font-weight: 600;
  }
</style>
