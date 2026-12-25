<script lang="ts">
  import type { Snippet } from "svelte";
  import { i18n } from "../i18n/index.svelte.ts";
  import IconButton from "./IconButton.svelte";
  import { uid } from "./types.ts";

  /** Stops everything until it is answered. As a `sheet`, it comes from the right and keeps the screen in sight. */
  interface Props {
    open: boolean;
    title: string;
    kind?: "dialog" | "sheet";
    children: Snippet;
    actions?: Snippet;
    onclose: () => void;
  }
  let { open, title, kind = "dialog", children, actions, onclose }: Props = $props();
  const id = uid("dialog");
  let element: HTMLDialogElement;

  $effect(() => {
    if (open && !element.open) element.showModal();
    else if (!open && element.open) element.close();
  });
</script>

<!-- A click on the dialog itself, and not on what is inside, is a click on the dark area around it. Esc does the same. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
  bind:this={element}
  class={kind}
  aria-labelledby={id}
  {onclose}
  onclick={(event) => event.target === element && element.close()}
>
  <div class="inside">
    <header>
      <h2 {id} class="t-panel-title">{title}</h2>
      <IconButton symbol="×" label={i18n.m.ui.close} onclick={() => element.close()} />
    </header>
    <div class="content">{@render children()}</div>
    {#if actions}<footer>{@render actions()}</footer>{/if}
  </div>
</dialog>

<style>
  dialog {
    border: 1px solid var(--line-strong);
    background: var(--panel);
    color: var(--ink);
    padding: 0;
    overflow: hidden;
  }

  dialog::backdrop {
    background: var(--overlay);
  }

  .dialog {
    width: min(560px, calc(100vw - 80px));
    max-height: calc(100vh - 80px);
    border-radius: var(--radius-figure);
  }

  .sheet {
    width: min(460px, calc(100vw - 80px));
    height: 100vh;
    max-height: none;
    margin: 0 0 0 auto;
    border-width: 0 0 0 1px;
  }

  dialog[open] {
    animation: rise var(--motion-slow) var(--easing);
  }

  .sheet[open] {
    animation-name: slide;
  }

  .inside {
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    padding: var(--space-20) var(--space-26);
    height: 100%;
    max-height: inherit;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-14);
  }

  .content {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    line-height: 1.45;
  }

  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-8);
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @keyframes slide {
    from {
      transform: translateX(40px);
      opacity: 0;
    }
  }
</style>
