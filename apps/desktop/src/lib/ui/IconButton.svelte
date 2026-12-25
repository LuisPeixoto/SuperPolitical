<script lang="ts">
  import Icon from "./Icon.svelte";

  /** A button without a word. `label` is what a screen reader says and what appears when the pointer rests on it. */
  let {
    icon,
    label,
    symbol,
    disabled = false,
    onclick,
  }: { icon?: string; label: string; symbol?: string; disabled?: boolean; onclick?: () => void } = $props();
</script>

<button type="button" aria-label={label} title={label} {disabled} {onclick}>
  {#if icon}<Icon name={icon} size={18} />{:else}<span aria-hidden="true">{symbol}</span>{/if}
</button>

<style>
  button {
    width: var(--control-small);
    height: var(--control-small);
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
    background: transparent;
    padding: 0;
    font-size: var(--size-control-large);
    font-weight: 600;
    transition: background var(--motion-fast) var(--easing);
  }

  button:hover:not(:disabled) {
    background: var(--raised);
    border-color: var(--ink);
  }

  button:disabled {
    color: var(--muted);
    border-color: var(--line);
    cursor: not-allowed;
  }
</style>
