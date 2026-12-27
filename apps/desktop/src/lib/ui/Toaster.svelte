<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";
  import { toasts, type Toast } from "./toasts.svelte.ts";
  import { tone } from "./types.ts";

  let { list = toasts.list, inline = false }: { list?: readonly Toast[]; inline?: boolean } = $props();

  /** An open dialog covers everything outside it and takes no clicks there, so the notices move into it while it is open. */
  function follow(element: HTMLElement) {
    if (inline) return;
    const home = element.parentElement!;
    const place = () => {
      const open = [...document.querySelectorAll<HTMLElement>("dialog[open]")].at(-1) ?? home;
      if (element.parentElement !== open) open.append(element);
    };
    $effect(() => {
      void list.length;
      place();
    });
    // `close` does not go up the page, but it can be heard on the way down.
    document.addEventListener("close", place, true);
    return () => {
      document.removeEventListener("close", place, true);
      element.remove();
    };
  }
</script>

<div class={["toaster", { inline }]} role="status" {@attach follow}>
  {#each list as toast (toast.id)}
    <div class="toast" style:border-color={tone(toast.tone)}>
      {#if toast.tone === "warning" || toast.tone === "critical"}<span style:color={tone(toast.tone)}>
          <Icon name="alert" size={20} />
        </span>{/if}
      <span class="t-row text">{toast.text}</span>
      {#if toast.action}<Button size="small" onclick={() => (toast.action?.run(), toasts.dismiss(toast.id))}>
          {toast.action.label}
        </Button>{/if}
      <IconButton symbol="×" label={i18n.m.ui.dismiss} onclick={() => toasts.dismiss(toast.id)} />
    </div>
  {/each}
</div>

<style>
  .toaster {
    position: fixed;
    right: var(--space-20);
    bottom: var(--space-20);
    z-index: 40;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    width: min(440px, calc(100vw - 40px));
  }

  .inline {
    position: static;
  }

  .toast {
    display: flex;
    align-items: center;
    gap: var(--space-12);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-nav);
    padding: var(--space-10) var(--space-14);
    animation: arrive var(--motion-slow) var(--easing);
  }

  .text {
    flex: 1;
    min-width: 0;
  }

  @keyframes arrive {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
