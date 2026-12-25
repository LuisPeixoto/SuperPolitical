<script lang="ts">
  import { scale, trend, type Point } from "./geometry.ts";

  /** Two indicators, one against the other, and the line that follows them best. */
  let {
    label,
    points,
    across,
    up,
    height = 230,
  }: { label: string; points: readonly Point[]; across: string; up: string; height?: number } = $props();
  let width = $state(440);
  const x = $derived(scale(Math.min(...points.map((p) => p.x)), Math.max(...points.map((p) => p.x)), 30, width - 16));
  const y = $derived(scale(Math.min(...points.map((p) => p.y)), Math.max(...points.map((p) => p.y)), height - 44, 24));
  const best = $derived(trend(points));
  const ends = $derived([Math.min(...points.map((p) => p.x)), Math.max(...points.map((p) => p.x))] as const);
</script>

<div bind:clientWidth={width}>
  <svg {width} {height} viewBox="0 0 {width} {height}" role="img" aria-label={label}>
    <path d="M14 8V{height - 28}H{width}" fill="none" stroke="var(--line)" stroke-width="2" />
    <path
      d="M{x(ends[0])} {y(best.start + best.slope * ends[0])}L{x(ends[1])} {y(best.start + best.slope * ends[1])}"
      stroke="var(--you)"
      stroke-width="2.500"
      stroke-dasharray="7 5"
    />
    {#each points as point, i (i)}<circle
        cx={x(point.x)}
        cy={y(point.y)}
        r="4.500"
        fill="var(--positive)"
        fill-opacity=".85"
      />{/each}
    <text x={width} y={height - 8} text-anchor="end">{across}</text>
    <text x="24" y="16">{up}</text>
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
  }
</style>
