<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import { tone as color, type Tone } from "./types.ts";

  /** An answer, an order or a mode, with what it causes. */
  interface Props {
    title: string;
    text?: string;
    effect?: string;
    tone?: Tone;
    icon?: string;
    selected?: boolean;
    disabled?: boolean;
    children?: Snippet;
    onclick?: () => void;
  }
  let { title, text, effect, tone, icon, selected = false, disabled = false, children, onclick }: Props = $props();
</script>

<button type="button" aria-pressed={selected} {disabled} {onclick}>
  {#if icon}<span class="ring"><Icon name={icon} size={22} /></span>{/if}
  <strong class="t-control-large">{title}</strong>
  {#if text}<span class="t-base body">{text}</span>{/if}
  {@render children?.()}
  {#if effect}<span class="t-row effect" style:color={color(tone, "muted")}>{effect}</span>{/if}
</button>

<style>
  button {
    text-align: left;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-card);
    padding: var(--space-16);
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    min-width: 0;
    width: 100%;
    transition: background var(--motion-fast) var(--easing);
  }

  button:hover:not(:disabled) {
    background: var(--raised);
  }

  button[aria-pressed="true"] {
    border-color: var(--you);
    box-shadow: inset 0 0 0 1px var(--you);
  }

  button:disabled {
    color: var(--muted);
    border-color: var(--line);
    cursor: not-allowed;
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

  button[aria-pressed="true"] .ring {
    color: var(--you);
  }

  .effect {
    margin-top: auto;
  }
</style>
