<script lang="ts">
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import IconButton from "./IconButton.svelte";

  /** Small steps up and down, for amounts where each unit matters, such as billions in a budget. */
  interface Props {
    label: string;
    value: number;
    text: string;
    min?: number;
    max?: number;
    step?: number;
    onchange?: (value: number) => void;
  }
  let { label, value, text, min = -Infinity, max = Infinity, step = 1, onchange }: Props = $props();
</script>

<div role="group" aria-label={label}>
  <IconButton
    symbol="−"
    label={fill(i18n.m.ui.decrease, { label })}
    disabled={value <= min}
    onclick={() => onchange?.(Math.max(min, value - step))}
  />
  <output class="t-row numbers">{text}</output>
  <IconButton
    symbol="+"
    label={fill(i18n.m.ui.increase, { label })}
    disabled={value >= max}
    onclick={() => onchange?.(Math.min(max, value + step))}
  />
</div>

<style>
  div {
    display: inline-flex;
    align-items: center;
    gap: var(--space-8);
  }

  output {
    min-width: 48px;
    text-align: center;
  }
</style>
