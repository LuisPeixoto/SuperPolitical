<script lang="ts" generics="T extends string">
  /** A few choices joined in one control, such as the speed of time. `text` is what is seen and `label` what it means. */
  interface Props {
    label: string;
    options: readonly { value: T; text: string; label: string }[];
    value: T;
    onchange?: (value: T) => void;
  }
  let { label, options, value, onchange }: Props = $props();
</script>

<div role="group" aria-label={label}>
  {#each options as option (option.value)}
    <button
      type="button"
      title={option.label}
      aria-pressed={option.value === value}
      onclick={() => option.value !== value && onchange?.(option.value)}
    >
      <span aria-hidden="true">{option.text}</span><span class="hidden-text">{option.label}</span>
    </button>
  {/each}
</div>

<style>
  div {
    display: flex;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-pill);
    padding: 0;
  }

  button {
    position: relative;
    width: var(--control);
    height: var(--control);
    border: 0;
    border-radius: var(--radius-pill);
    background: transparent;
    padding: 0;
    font-size: var(--size-base);
    font-weight: 600;
  }

  button:hover {
    background: var(--raised);
  }

  button[aria-pressed="true"] {
    background: var(--ink);
    color: var(--bg);
  }
</style>
