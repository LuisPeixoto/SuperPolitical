<script lang="ts">
  import { tone, type Tone } from "../ui/types.ts";

  /** Two groups by age, facing each other. The oldest are at the top. */
  let {
    label,
    rows,
    left,
    right,
  }: { label: string; rows: readonly { name: string; left: number; right: number }[]; left: Tone; right: Tone } =
    $props();
  const max = $derived(Math.max(1, ...rows.flatMap((row) => [row.left, row.right])));
</script>

<div role="img" aria-label="{label}: {rows.map((row) => `${row.name}, ${row.left}, ${row.right}`).join('; ')}">
  {#each rows as row (row.name)}
    <span class="bar left" style:width="{(row.left / max) * 100}%" style:background={tone(left)}></span>
    <span class="t-caption muted">{row.name}</span>
    <span class="bar" style:width="{(row.right / max) * 100}%" style:background={tone(right)}></span>
  {/each}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: var(--space-10) var(--space-8);
  }

  .t-caption {
    text-align: center;
    white-space: nowrap;
  }

  .bar {
    height: 16px;
    border-radius: var(--radius-pill);
  }

  .left {
    justify-self: end;
  }
</style>
