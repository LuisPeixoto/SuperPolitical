<script lang="ts">
  import { uid } from "./types.ts";

  let {
    label,
    hint,
    checked,
    disabled = false,
    onchange,
  }: {
    label: string;
    hint?: string;
    checked: boolean;
    disabled?: boolean;
    onchange?: (checked: boolean) => void;
  } = $props();
  const id = uid("switch");
</script>

<div class="row">
  <span class="words">
    <label class="t-row name" for={id} id="{id}-name">{label}</label>
    {#if hint}<span class="t-caption muted" id="{id}-hint">{hint}</span>{/if}
  </span>
  <button
    {id}
    type="button"
    role="switch"
    aria-labelledby="{id}-name"
    aria-checked={checked}
    aria-describedby={hint ? `${id}-hint` : undefined}
    {disabled}
    onclick={() => onchange?.(!checked)}
  >
    <span class="knob"></span>
  </button>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-14);
    min-height: var(--control-large);
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .name {
    font-weight: 400;
  }

  button {
    width: 48px;
    height: 28px;
    flex: none;
    border: 0;
    border-radius: var(--radius-pill);
    background: var(--off);
    padding: var(--space-3);
    transition: background var(--motion-base) var(--easing);
  }

  .knob {
    display: block;
    width: 22px;
    height: 22px;
    border-radius: var(--radius-pill);
    background: var(--ink);
    transition: transform var(--motion-base) var(--easing);
  }

  button[aria-checked="true"] {
    background: var(--you);
  }

  button[aria-checked="true"] .knob {
    transform: translateX(20px);
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
