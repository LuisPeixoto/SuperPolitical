<script lang="ts" generics="T extends string">
  import Icon from "./Icon.svelte";

  /** The layers of the map. Any number can be on at once. A layer whose system does not exist yet is not in the list. */
  let {
    label,
    layers,
    on,
    onchange,
  }: {
    label: string;
    layers: readonly { value: T; label: string; icon: string }[];
    on: readonly T[];
    onchange?: (on: T[]) => void;
  } = $props();
</script>

<div role="group" aria-label={label}>
  {#each layers as layer (layer.value)}
    {const pressed = $derived(on.includes(layer.value))}
    <button
      type="button"
      aria-pressed={pressed}
      title={layer.label}
      onclick={() => onchange?.(pressed ? on.filter((v) => v !== layer.value) : [...on, layer.value])}
    >
      <Icon name={layer.icon} size={18} current={pressed} /><span>{layer.label}</span>
    </button>
  {/each}
</div>

<style>
  div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--overlay);
    border: 1px solid var(--line);
    border-radius: var(--radius-pill);
    padding: var(--space-3);
    min-width: 0;
    container-type: inline-size;
    overflow-x: auto;
    scrollbar-width: none;
  }

  button {
    height: var(--control);
    border: 1px solid transparent;
    border-radius: var(--radius-pill);
    background: transparent;
    padding: 0 var(--space-10);
    display: flex;
    align-items: center;
    gap: var(--space-6);
    font-size: var(--size-caption);
    white-space: nowrap;
  }

  button:hover {
    border-color: var(--line-strong);
  }

  button[aria-pressed="true"] {
    background: var(--raised);
    border-color: var(--ink);
    font-weight: 600;
  }

  /* In a narrow map the words give their place to the icons; the name stays in the title. */
  @container (max-width: 1320px) {
    button:nth-last-child(n + 9) span,
    button:nth-last-child(n + 9) ~ button:not([aria-pressed="true"]) span {
      display: none;
    }
  }

  @container (max-width: 760px) {
    button:not([aria-pressed="true"]) span {
      display: none;
    }
  }
</style>
