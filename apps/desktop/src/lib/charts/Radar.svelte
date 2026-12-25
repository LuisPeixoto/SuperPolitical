<script lang="ts">
  import { tone as color, type Tone } from "../ui/types.ts";
  import { path, polygon } from "./geometry.ts";

  let {
    label,
    axes,
    tone = "party-1",
    size = 300,
  }: { label: string; axes: readonly { name: string; value: number }[]; tone?: Tone; size?: number } = $props();
  const reach = $derived(size * 0.27);
  const names = $derived(
    polygon(
      axes.map(() => 100),
      100,
      reach * 1.22,
    ),
  );
  const side = (x: number) => (Math.abs(x) < 1 ? "middle" : x > 0 ? "start" : "end");
</script>

<svg
  width={size}
  height={size * 0.86}
  viewBox="{-size / 2} {-size * 0.43} {size} {size * 0.86}"
  role="img"
  aria-label="{label}: {axes.map((axis) => `${axis.name} ${axis.value}`).join(', ')}"
>
  {#each [33, 66, 100] as share (share)}<path
      d={path(
        polygon(
          axes.map(() => share),
          100,
          reach,
        ),
        true,
      )}
      fill="none"
      stroke="var(--line)"
      stroke-width="1.500"
    />{/each}
  <path
    d={path(
      polygon(
        axes.map((axis) => axis.value),
        100,
        reach,
      ),
      true,
    )}
    fill={color(tone)}
    fill-opacity=".28"
    stroke={color(tone)}
    stroke-width="2.500"
  />
  {#each axes as axis, i (axis.name)}<text x={names[i]!.x} y={names[i]!.y + 5} text-anchor={side(names[i]!.x)}>
      {axis.name}
      {axis.value}
    </text>{/each}
</svg>

<style>
  svg {
    display: block;
    max-width: 100%;
    overflow: visible;
  }

  text {
    fill: var(--ink);
    font-size: var(--size-caption);
  }
</style>
