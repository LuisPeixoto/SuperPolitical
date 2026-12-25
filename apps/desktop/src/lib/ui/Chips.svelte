<script lang="ts" generics="T extends string">
  import ChipRow from "./ChipRow.svelte";
  import type { Option } from "./types.ts";

  /** Choices as pills, exactly one at a time. */
  interface Props {
    label: string;
    options: readonly Option<T>[];
    value: T;
    disabled?: boolean;
    onchange?: (value: T) => void;
  }
  let { label, options, value, disabled, onchange }: Props = $props();
</script>

<ChipRow
  {label}
  {options}
  {disabled}
  chosen={[value]}
  onpress={(pressed) => pressed !== value && onchange?.(pressed)}
/>
