<script lang="ts">
  import { tone, type Tone } from "./types.ts";

  /** Moments in order. `row` shows a life across the screen; `column` shows a decision and what came after it. */
  let {
    moments,
    direction = "row",
    label,
  }: {
    moments: readonly { when: string; title: string; text?: string; tone?: Tone }[];
    direction?: "row" | "column";
    label: string;
  } = $props();
</script>

<ol class={direction} aria-label={label}>
  {#each moments as moment, i (i)}
    <li style:--mark={tone(moment.tone, "off")}>
      {#if direction === "row"}
        <strong class="t-control-large">{moment.when}</strong>
        <span class="t-detail body">{moment.title}</span>
      {:else}
        <span class="t-caption muted">{moment.when}</span>
        <span class="t-row">{moment.title}</span>
        {#if moment.text}<span class="t-detail body">{moment.text}</span>{/if}
      {/if}
    </li>
  {/each}
</ol>

<style>
  .row {
    display: grid;
    /* Large letters in a small window take a second line instead of being cut. */
    grid-template-columns: repeat(auto-fit, minmax(calc(100px * var(--text-scale)), 1fr));
    gap: var(--space-12);
  }

  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .row li {
    border-top: 4px solid var(--mark);
    padding-top: var(--space-8);
  }

  .row strong {
    font-weight: 800;
  }

  .column li {
    position: relative;
    padding: 0 0 var(--space-16) var(--space-26);
  }

  .column li::before {
    content: "";
    position: absolute;
    left: 0;
    top: 2px;
    width: 14px;
    height: 14px;
    border-radius: var(--radius-pill);
    background: var(--mark);
  }

  .column li:not(:last-child)::after {
    content: "";
    position: absolute;
    left: 6px;
    top: 20px;
    bottom: 2px;
    width: 2px;
    background: var(--line);
  }
</style>
