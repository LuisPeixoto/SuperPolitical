<script lang="ts">
  import { tone, type Part } from "./types.ts";

  /** A whole divided in parts, such as votes. Each part is written below or in a legend. */
  let {
    parts,
    label,
    height = 16,
    showLabels = false,
  }: { parts: readonly Part[]; label: string; height?: number; showLabels?: boolean } = $props();
  /** These colours fill a bar well but are too dark for words. */
  const quiet = new Set<Part["tone"]>(["undecided", "off", "party-3"]);
</script>

<div class="whole" role="img" aria-label={`${label}: ${parts.map((part) => part.label ?? part.value).join(", ")}`}>
  <div class="bar" style:height="{height}px">
    {#each parts as part, i (i)}{#if part.value > 0}<span style:flex={part.value} style:background={tone(part.tone)}
        ></span>{/if}{/each}
  </div>
  {#if showLabels}
    <div class="labels t-base">
      {#each parts as part, i (i)}<span style:color={tone(quiet.has(part.tone) ? "muted" : part.tone)}>
          {part.label}
        </span>{/each}
    </div>
  {/if}
</div>

<style>
  .whole {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .bar {
    display: flex;
    gap: var(--space-3);
  }

  .bar span {
    border-radius: var(--radius-pill);
    min-width: 4px;
  }

  .labels {
    display: flex;
    justify-content: space-between;
    gap: var(--space-8);
    font-weight: 600;
  }
</style>
