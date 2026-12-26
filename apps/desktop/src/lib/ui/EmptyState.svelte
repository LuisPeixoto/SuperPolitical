<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  /** Nothing to show, and what to do about it. `main`: it is the whole screen, so its title is the one of the screen. */
  let {
    title,
    text,
    icon = "search",
    main = false,
    children,
  }: { title: string; text?: string; icon?: string; main?: boolean; children?: Snippet } = $props();
</script>

<div class="state">
  <span class="ring"><Icon name={icon} size={26} /></span>
  <svelte:element this={main ? "h1" : "strong"} class="t-card-title-small">{title}</svelte:element>
  {#if text}<p class="t-base body">{text}</p>{/if}
  {@render children?.()}
</div>

<style>
  .state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-10);
    padding: var(--space-20);
    text-align: center;
  }

  .ring {
    width: var(--avatar-large);
    height: var(--avatar-large);
    border: 2px solid var(--line-strong);
    border-radius: var(--radius-pill);
    color: var(--muted);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  p {
    max-width: 380px;
  }
</style>
