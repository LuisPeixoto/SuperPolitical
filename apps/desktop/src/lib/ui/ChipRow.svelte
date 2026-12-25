<script lang="ts" generics="T extends string">
  import type { Option } from "./types.ts";

  /** The row of pills shared by Chips (one choice) and ChipSet (any number). Screens use those two, never this one. */
  interface Props {
    label: string;
    options: readonly Option<T>[];
    chosen: readonly T[];
    disabled?: boolean;
    onpress: (value: T) => void;
  }
  let { label, options, chosen, disabled = false, onpress }: Props = $props();
</script>

<div role="group" aria-label={label}>
  {#each options as option (option.value)}
    <button type="button" aria-pressed={chosen.includes(option.value)} {disabled} onclick={() => onpress(option.value)}>
      {option.label}
    </button>
  {/each}
</div>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-6);
  }

  button {
    height: var(--control-small);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
    background: transparent;
    padding: 0 var(--space-14);
    font-size: var(--size-detail);
    font-weight: 600;
    white-space: nowrap;
    transition: background var(--motion-fast) var(--easing);
  }

  button:hover:not(:disabled) {
    border-color: var(--ink);
    background: var(--raised);
  }

  button[aria-pressed="true"],
  button[aria-pressed="true"]:hover:not(:disabled) {
    background: var(--ink);
    border-color: var(--ink);
    color: var(--bg);
  }

  button:disabled {
    color: var(--muted);
    border-color: var(--line);
    cursor: not-allowed;
  }
</style>
