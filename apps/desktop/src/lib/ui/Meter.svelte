<script lang="ts">
  import Gloss from "./Gloss.svelte";
  import Bar from "./Bar.svelte";
  import type { Tone } from "./types.ts";

  let {
    label,
    value,
    text,
    tone = "positive",
    small = false,
  }: { label: string; value: number; text?: string; tone?: Tone; small?: boolean } = $props();
</script>

<div>
  <span class="head">
    <span class={small ? "t-caption muted" : "t-base"}><Gloss text={label} /></span><span
      class={[small ? "t-caption" : "t-base", "value numbers"]}
    >
      {text ?? value}
    </span>
  </span>
  <Bar {value} {tone} />
</div>

<style>
  div {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    min-width: 0;
  }

  .head {
    display: flex;
    justify-content: space-between;
    gap: var(--space-8);
  }

  .value {
    font-weight: 600;
    text-align: right;
  }
</style>
