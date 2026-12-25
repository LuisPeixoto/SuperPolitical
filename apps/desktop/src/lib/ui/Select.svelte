<script lang="ts" generics="T extends string">
  import { uid, type Option } from "./types.ts";

  /** A list to choose one. It is drawn by us because each system draws its own in a different size and colour. */
  interface Props {
    label: string;
    options: readonly Option<T>[];
    value: T;
    hideLabel?: boolean;
    disabled?: boolean;
    onchange?: (value: T) => void;
  }
  let { label, options, value, hideLabel = false, disabled = false, onchange }: Props = $props();
  const id = uid("select");
  let open = $state(false);
  let active = $state(0);
  let root: HTMLElement;
  let typed = "";
  let typedAt = 0;
  const current = $derived(options.find((option) => option.value === value));

  function show() {
    active = Math.max(
      0,
      options.findIndex((option) => option.value === value),
    );
    open = true;
  }
  function choose(index: number) {
    const option = options[index];
    open = false;
    if (option && option.value !== value) onchange?.(option.value);
  }
  function move(to: number) {
    active = Math.min(options.length - 1, Math.max(0, to));
    document.getElementById(`${id}-${active}`)?.scrollIntoView({ block: "nearest" });
  }
  function key(event: KeyboardEvent) {
    const handled = () => event.preventDefault();
    if (!open) {
      if (["ArrowDown", "ArrowUp", "Enter", " "].includes(event.key)) (handled(), show());
      return;
    }
    if (event.key === "Escape") (handled(), event.stopPropagation(), (open = false));
    else if (event.key === "Tab") open = false;
    else if (event.key === "ArrowDown") (handled(), move(active + 1));
    else if (event.key === "ArrowUp") (handled(), move(active - 1));
    else if (event.key === "Home") (handled(), move(0));
    else if (event.key === "End") (handled(), move(options.length - 1));
    else if (event.key === "Enter" || event.key === " ") (handled(), choose(active));
    else if (event.key.length === 1) {
      typed = event.timeStamp - typedAt > 700 ? event.key : typed + event.key;
      typedAt = event.timeStamp;
      const found = options.findIndex((option) =>
        option.label.toLocaleLowerCase().startsWith(typed.toLocaleLowerCase()),
      );
      if (found >= 0) move(found);
    }
  }
</script>

<svelte:window onpointerdown={(event) => open && !root.contains(event.target as Node) && (open = false)} />

<div class="row" bind:this={root}>
  <span class={["t-row label", { "hidden-text": hideLabel }]} id="{id}-label">{label}</span>
  <div class="box">
    <button
      type="button"
      role="combobox"
      aria-haspopup="listbox"
      aria-expanded={open}
      aria-controls="{id}-list"
      aria-labelledby="{id}-label {id}-value"
      aria-activedescendant={open ? `${id}-${active}` : undefined}
      {disabled}
      onclick={() => (open ? (open = false) : show())}
      onkeydown={key}
    >
      <span id="{id}-value" class="value" title={current?.label}>{current?.label}</span>
      <svg width="12" height="8" viewBox="0 0 12 8" aria-hidden="true">
        <path
          d="M1.5 1.5 6 6l4.500-4.500"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
    </button>
    {#if open}
      <ul id="{id}-list" role="listbox" aria-labelledby="{id}-label">
        {#each options as option, index (option.value)}
          <!-- The keyboard is handled by the button, which keeps the focus. -->
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <li
            class={{ active: index === active }}
            id="{id}-{index}"
            role="option"
            aria-selected={option.value === value}
            onpointerenter={() => (active = index)}
            onclick={() => choose(index)}
          >
            {option.label}
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-14);
    min-height: var(--control-large);
  }

  .label {
    font-weight: 400;
  }

  .box {
    position: relative;
    min-width: 0;
  }

  button {
    min-width: 190px;
    max-width: 100%;
    height: 38px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
    background: transparent;
    padding: 0 var(--space-16);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-10);
    font-size: var(--size-row);
    font-weight: 600;
  }

  button:hover:not(:disabled),
  button[aria-expanded="true"] {
    border-color: var(--ink);
    background: var(--raised);
  }

  button:disabled {
    color: var(--muted);
    border-color: var(--line);
    cursor: not-allowed;
  }

  .value {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  svg {
    flex: none;
    color: var(--muted);
  }

  ul {
    position: absolute;
    z-index: 20;
    top: calc(100% + 6px);
    right: 0;
    min-width: 100%;
    max-height: 280px;
    overflow-y: auto;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-nav);
    padding: var(--space-6);
  }

  li {
    height: var(--control-small);
    border-radius: var(--radius-tile);
    padding: 0 var(--space-12);
    display: flex;
    align-items: center;
    font-size: var(--size-row);
    white-space: nowrap;
    cursor: pointer;
  }

  li.active {
    background: var(--raised);
  }

  li[aria-selected="true"] {
    font-weight: 600;
    color: var(--you);
  }
</style>
