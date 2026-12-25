<script lang="ts">
  import Meter from "../ui/Meter.svelte";
  import type { Tone } from "../ui/types.ts";

  /** Several amounts beside each other, each one with its name and its number. The largest fills its line. */
  let {
    rows,
    tone = "positive",
    most,
  }: {
    rows: readonly { label: string; value: number; text: string; tone?: Tone }[];
    tone?: Tone;
    most?: number;
  } = $props();
  const top = $derived(most ?? Math.max(1e-9, ...rows.map((row) => Math.abs(row.value))));
</script>

<div>
  {#each rows as row (row.label)}
    <Meter small label={row.label} value={(Math.abs(row.value) / top) * 100} text={row.text} tone={row.tone ?? tone} />
  {/each}
</div>

<style>
  div {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--space-8);
  }
</style>
