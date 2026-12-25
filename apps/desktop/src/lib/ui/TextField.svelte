<script lang="ts">
  import { uid } from "./types.ts";

  interface Props {
    label: string;
    value: string;
    placeholder?: string;
    hint?: string;
    /** What is wrong and how to fix it. */
    error?: string;
    lines?: number;
    maxlength?: number;
    disabled?: boolean;
    oninput?: (value: string) => void;
  }
  let {
    label,
    value = $bindable(),
    placeholder,
    hint,
    error,
    lines = 1,
    maxlength,
    disabled = false,
    oninput,
  }: Props = $props();
  const id = uid("field");
  const note = $derived(error ?? hint);
</script>

<div class="field">
  <label class="t-base muted" for={id}>{label}</label>
  {#if lines > 1}
    <textarea
      {id}
      rows={lines}
      bind:value
      {placeholder}
      {maxlength}
      {disabled}
      aria-invalid={!!error}
      aria-describedby={note ? `${id}-note` : undefined}
      oninput={() => oninput?.(value)}></textarea>
  {:else}
    <input
      {id}
      type="text"
      bind:value
      {placeholder}
      {maxlength}
      {disabled}
      aria-invalid={!!error}
      aria-describedby={note ? `${id}-note` : undefined}
      oninput={() => oninput?.(value)}
    />
  {/if}
  {#if note}<span id="{id}-note" class={["t-detail", { error, muted: !error }]}>{note}</span>{/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-width: 0;
  }

  input,
  textarea {
    width: 100%;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-field);
    background: var(--bg);
    padding: 0 var(--space-14);
    font-size: var(--size-control-large);
    user-select: text;
    -webkit-user-select: text;
  }

  input {
    height: var(--control-large);
  }

  textarea {
    padding: var(--space-12) var(--space-14);
    line-height: 1.4;
    resize: none;
  }

  ::placeholder {
    color: var(--muted);
    opacity: 1;
  }

  input:hover:not(:disabled),
  textarea:hover:not(:disabled) {
    border-color: var(--ink);
  }

  [aria-invalid="true"] {
    border-color: var(--critical);
  }

  :disabled {
    background: var(--raised);
    border-color: var(--raised);
    color: var(--muted);
    cursor: not-allowed;
  }

  .error {
    color: var(--critical);
  }
</style>
