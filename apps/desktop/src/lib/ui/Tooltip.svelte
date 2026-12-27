<script lang="ts">
  import type { Snippet } from "svelte";
  import { uid } from "./types.ts";

  /** A short explanation of what is under the pointer or in focus. Never the only place where something is said. */
  let {
    text,
    children,
    side = "top",
    lazy = false,
  }: {
    text: string;
    children: Snippet<[string]>;
    side?: "top" | "bottom";
    /** Not in the page until it is asked for, for labels with little room. */ lazy?: boolean;
  } = $props();
  const id = uid("tip");
  let shown = $state(false);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span
  class="anchor"
  onpointerenter={() => (shown = true)}
  onpointerleave={() => (shown = false)}
  onfocusin={() => (shown = true)}
  onfocusout={() => (shown = false)}
  onkeydown={(event) => event.key === "Escape" && (shown = false)}
>
  {@render children(id)}
  {#if shown || !lazy}<span {id} role="tooltip" class={[`tip t-detail ${side}`, { shown }]}>{text}</span>{/if}
</span>

<style>
  .anchor {
    position: relative;
    display: inline-flex;
  }

  .tip {
    position: absolute;
    left: 50%;
    z-index: 30;
    width: max-content;
    max-width: 280px;
    transform: translateX(-50%);
    background: var(--ink);
    color: var(--bg);
    border-radius: var(--radius-tile);
    padding: var(--space-8) var(--space-12);
    visibility: hidden;
    opacity: 0;
    transition: opacity var(--motion-fast) var(--easing);
    pointer-events: none;
  }

  .top {
    bottom: calc(100% + 8px);
  }

  .bottom {
    top: calc(100% + 8px);
  }

  .shown {
    visibility: visible;
    opacity: 1;
  }
</style>
