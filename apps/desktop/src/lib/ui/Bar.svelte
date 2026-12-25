<script lang="ts">
  import { tone as color, type Tone } from "./types.ts";

  /** How much, from 0 to 100. It never stands alone: a Meter or a table writes the number. */
  let {
    value,
    tone = "positive",
    size = "normal",
  }: { value: number; tone?: Tone; size?: "normal" | "large" } = $props();
  const width = $derived(Math.min(100, Math.max(0, value)));
</script>

<span class={["track", size]} aria-hidden="true">
  <span class="fill" style:width="{width}%" style:background={color(tone)}></span>
</span>

<style>
  .track {
    display: block;
    height: var(--bar);
    border-radius: var(--radius-pill);
    background: var(--raised);
    overflow: hidden;
  }

  .large {
    height: var(--bar-large);
  }

  .fill {
    display: block;
    height: 100%;
    transition: width var(--motion-slow) var(--easing);
  }
</style>
