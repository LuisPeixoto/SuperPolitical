<script lang="ts">
  import type { Snippet } from "svelte";
  import { i18n } from "../../i18n/index.svelte.ts";
  import Symbol from "../../ui/Symbol.svelte";

  /** The top of a scene: where it is, when it is, and the way out. */
  let { title, text, children }: { title: string; text: string; children?: Snippet } = $props();
</script>

<header>
  <a href="#/" aria-label={i18n.m.play.day.menu}><Symbol size={44} /></a>
  <div class="where">
    <strong class="t-lead">{title}</strong>
    <span class="t-base">{text}</span>
  </div>
  {#if children}<div class="more">{@render children()}</div>{/if}
</header>

<style>
  header {
    position: relative;
    z-index: 2;
    display: flex;
    align-items: center;
    gap: var(--space-16);
    padding: var(--space-26) var(--space-40) 0;
  }

  .where {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  span {
    color: var(--body);
  }

  .more {
    display: flex;
    align-items: center;
    gap: var(--space-12);
  }
</style>
