<script lang="ts">
  import { tone as color, type Tone } from "./types.ts";

  let { text, tone = "muted" }: { text: string; tone?: Tone } = $props();
</script>

<span class="tag t-caption" style:color={color(tone)}>{text}</span>

<style>
  .tag {
    flex: none;
    align-self: center;
    border: 1px solid currentColor;
    border-radius: var(--radius-pill);
    padding: var(--space-2) var(--space-8);
    white-space: nowrap;
  }
</style>
