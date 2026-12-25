<script lang="ts">
  import Icon from "./Icon.svelte";
  import { tone, type Tone } from "./types.ts";

  /** Why something happened, from the first cause to the effect. */
  let { causes, label }: { causes: readonly { icon: string; text: string; tone: Tone }[]; label: string } = $props();
</script>

<ol aria-label={label}>
  {#each causes as cause, i (i)}
    <li>
      {#if i > 0}<svg class="arrow" viewBox="0 0 24 14" width="24" height="14" aria-hidden="true">
          <path
            d="M1 7h20M16 2l5 5-5 5"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>{/if}
      <span class="step">
        <span class="ring" style:color={tone(cause.tone)}><Icon name={cause.icon} size={23} /></span><span
          class="t-detail"
        >
          {cause.text}
        </span>
      </span>
    </li>
  {/each}
</ol>

<style>
  ol {
    display: flex;
    align-items: flex-start;
  }

  li {
    flex: 1;
    display: flex;
    min-width: 0;
  }

  .arrow {
    flex: none;
    margin-top: var(--space-16);
    color: var(--muted);
  }

  .step {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-8);
    text-align: center;
  }

  .ring {
    width: var(--control-large);
    height: var(--control-large);
    border: 2px solid currentColor;
    border-radius: var(--radius-pill);
    display: flex;
    align-items: center;
    justify-content: center;
  }
</style>
