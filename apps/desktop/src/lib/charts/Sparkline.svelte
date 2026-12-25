<script lang="ts">
  import { tone as color, type Tone } from "../ui/types.ts";
  import { line, path, scale } from "./geometry.ts";

  /** The direction of a number, beside the number. It has no axis because it is not meant to be read, only seen. */
  let {
    values,
    tone = "positive",
    width = 36,
    height = 26,
  }: { values: readonly number[]; tone?: Tone; width?: number; height?: number } = $props();
  const d = $derived(
    path(
      line(
        values,
        (i) => (i * width) / Math.max(1, values.length - 1),
        scale(Math.min(...values), Math.max(...values), height - 3, 3),
      ),
    ),
  );
</script>

<svg {width} {height} viewBox="0 0 {width} {height}" aria-hidden="true">
  <path {d} fill="none" stroke={color(tone)} stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
</svg>

<style>
  svg {
    display: block;
    flex: none;
    overflow: visible;
  }
</style>
