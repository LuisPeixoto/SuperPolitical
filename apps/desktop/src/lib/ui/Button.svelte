<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    children: Snippet;
    /** One primary per area: it is the main action, and the only one in the player's colour. `soft` is the suggested answer when there are several. */
    variant?: "primary" | "secondary" | "soft" | "quiet" | "danger";
    size?: "small" | "normal" | "large" | "hero";
    icon?: string;
    href?: string;
    disabled?: boolean;
    /** Something is happening because of this button. It stays in place and does not answer again. */
    busy?: boolean;
    full?: boolean;
    title?: string;
    onclick?: (event: MouseEvent) => void;
  }
  let {
    children,
    variant = "secondary",
    size = "normal",
    icon,
    href,
    disabled = false,
    busy = false,
    full = false,
    title,
    onclick,
  }: Props = $props();
</script>

{#snippet inside()}
  {#if icon}<Icon name={icon} size={18} />{/if}
  <span class="text">{@render children()}</span>
{/snippet}

{#if href && !disabled}
  <a class={[`button ${variant} ${size}`, { full }]} {href} {title}>{@render inside()}</a>
{:else}
  <button
    type="button"
    class={[`button ${variant} ${size}`, { full, busy }]}
    {disabled}
    {title}
    aria-busy={busy || undefined}
    onclick={busy ? undefined : onclick}
  >
    {@render inside()}
  </button>
{/if}

<style>
  .button {
    height: var(--control);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
    background: transparent;
    color: var(--ink);
    padding: 0 var(--space-16);
    font-size: var(--size-base);
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-8);
    text-decoration: none;
    white-space: nowrap;
    min-width: 0;
    transition:
      background var(--motion-fast) var(--easing),
      border-color var(--motion-fast) var(--easing);
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .button:hover {
    border-color: var(--ink);
    background: var(--raised);
  }

  .button:active {
    background: var(--line);
  }

  .primary {
    background: var(--you);
    border-color: var(--you);
    color: var(--bg);
  }

  .primary:hover {
    background: color-mix(in srgb, var(--you) 86%, var(--ink));
    border-color: transparent;
  }

  .primary:active {
    background: color-mix(in srgb, var(--you) 86%, var(--bg));
  }

  .soft {
    background: var(--raised);
  }

  .soft:hover {
    background: var(--line);
  }

  .quiet {
    border-color: transparent;
    color: var(--muted);
  }

  .quiet:hover {
    color: var(--ink);
    border-color: transparent;
  }

  .danger {
    border-color: var(--critical);
    color: var(--critical);
  }

  .danger:hover {
    border-color: var(--critical);
    background: color-mix(in srgb, var(--critical) 14%, transparent);
  }

  .small {
    height: var(--control-small);
  }

  .large {
    height: var(--control-large);
    padding: 0 var(--space-20);
    font-size: var(--size-lead);
  }

  .hero {
    height: var(--control-hero);
    padding: 0 var(--space-26);
    font-size: var(--size-control-large);
  }

  .full {
    width: 100%;
    padding: 0 var(--space-8);
  }

  button:disabled {
    background: var(--raised);
    border-color: var(--raised);
    color: var(--muted);
    cursor: not-allowed;
  }

  .busy {
    cursor: progress;
    animation: pulse var(--motion-loop) var(--easing) infinite alternate;
  }

  @keyframes pulse {
    to {
      opacity: 0.6;
    }
  }
</style>
