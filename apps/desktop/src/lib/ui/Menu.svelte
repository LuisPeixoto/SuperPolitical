<script lang="ts">
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import { uid } from "./types.ts";

  export interface MenuItem {
    label: string;
    icon?: string;
    danger?: boolean;
    disabled?: boolean;
    run: () => void;
  }
  let { label, items }: { label: string; items: readonly MenuItem[] } = $props();
  const id = uid("menu");
  let open = $state(false);
  let root: HTMLElement;
  let list = $state<HTMLElement>();

  const buttons = () => [...(list?.querySelectorAll<HTMLButtonElement>("button:not(:disabled)") ?? [])];
  $effect(() => {
    if (open) buttons()[0]?.focus();
  });
  function close() {
    open = false;
    root.querySelector("button")?.focus();
  }
  function key(event: KeyboardEvent) {
    const all = buttons();
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    const step = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: all.length - 1 }[event.key];
    if (step !== undefined) {
      event.preventDefault();
      all[(step + all.length) % all.length]?.focus();
    } else if (event.key === "Escape") {
      event.stopPropagation();
      close();
    } else if (event.key === "Tab") open = false;
  }
</script>

<svelte:window onpointerdown={(event) => open && !root.contains(event.target as Node) && (open = false)} />

<div class="menu" bind:this={root}>
  <Button onclick={() => (open = !open)}>{label}</Button>
  {#if open}
    <div {id} role="menu" aria-label={label} tabindex="-1" class="list" bind:this={list} onkeydown={key}>
      {#each items as item (item.label)}
        <button
          class={{ danger: item.danger }}
          type="button"
          role="menuitem"
          disabled={item.disabled}
          onclick={() => (close(), item.run())}
        >
          {#if item.icon}<Icon name={item.icon} size={18} />{/if}{item.label}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .menu {
    position: relative;
    display: inline-flex;
  }

  .list {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    z-index: 20;
    min-width: 220px;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-nav);
    padding: var(--space-6);
  }

  .list button {
    width: 100%;
    height: var(--control);
    border: 0;
    border-radius: var(--radius-tile);
    background: transparent;
    padding: 0 var(--space-12);
    display: flex;
    align-items: center;
    gap: var(--space-10);
    font-size: var(--size-row);
    text-align: left;
    white-space: nowrap;
  }

  .list button:hover:not(:disabled),
  .list button:focus-visible {
    background: var(--raised);
  }

  .danger {
    color: var(--critical);
  }

  .list button:disabled {
    color: var(--muted);
    cursor: not-allowed;
  }
</style>
