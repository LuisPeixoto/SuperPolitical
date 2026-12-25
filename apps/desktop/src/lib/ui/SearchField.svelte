<script lang="ts">
  import Icon from "./Icon.svelte";

  let {
    label,
    value = $bindable(),
    hero = false,
    onenter,
  }: { label: string; value: string; hero?: boolean; onenter?: (value: string) => void } = $props();
</script>

<label class={{ hero }}>
  <Icon name="search" size={hero ? 26 : 20} />
  <input
    type="search"
    aria-label={label}
    placeholder={label}
    bind:value
    onkeydown={(event) => event.key === "Enter" && onenter?.(value)}
  />
</label>

<style>
  label {
    display: flex;
    align-items: center;
    gap: var(--space-10);
    height: var(--control-large);
    border: 1px solid var(--line);
    border-radius: var(--radius-pill);
    background: var(--bg);
    padding: 0 var(--space-16);
    min-width: 0;
  }

  label:hover {
    border-color: var(--line-strong);
  }

  label:focus-within {
    border-color: var(--you);
  }

  .hero {
    height: 62px;
    border: 2px solid var(--you);
    padding: 0 var(--space-26);
  }

  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: none;
    padding: 0;
    font-size: var(--size-lead);
    appearance: none;
    user-select: text;
    -webkit-user-select: text;
  }

  .hero input {
    font-size: var(--size-panel-title);
  }

  ::placeholder {
    color: var(--muted);
    opacity: 1;
  }
</style>
