<script lang="ts">
  import { fill } from "../i18n/index.svelte.ts";
  import { uid } from "./types.ts";

  /** Colours to choose from, such as the tone of the skin in the portrait editor. Each one is also a number, for who does not see it. */
  interface Props {
    label: string;
    /** "{label} {number}": how each colour is read aloud. */
    option: string;
    colors: readonly string[];
    value: number;
    onchange?: (value: number) => void;
  }
  let { label, option, colors, value, onchange }: Props = $props();
  const id = uid("swatches");
</script>

<div class="swatches">
  <span class="t-base muted" {id}>{label}</span>
  <div role="group" aria-labelledby={id}>
    {#each colors as color, at (at)}
      <button
        type="button"
        style:background={color}
        aria-label={fill(option, { label, number: at + 1 })}
        aria-pressed={at === value}
        onclick={() => onchange?.(at)}
      ></button>
    {/each}
  </div>
</div>

<style>
  .swatches {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  div[role="group"] {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-10);
  }

  button {
    width: 40px;
    height: 40px;
    border: 2px solid var(--line-strong);
    border-radius: var(--radius-pill);
    padding: 0;
  }

  button[aria-pressed="true"] {
    outline: 3px solid var(--you);
    outline-offset: 2px;
  }
</style>
