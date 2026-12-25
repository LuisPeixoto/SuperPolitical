<script lang="ts" generics="T extends string">
  import ChipRow from "./ChipRow.svelte";
  import type { Option } from "./types.ts";

  /** Choices as pills, any number of them. */
  interface Props {
    label: string;
    options: readonly Option<T>[];
    values: readonly T[];
    disabled?: boolean;
    onchange?: (values: T[]) => void;
  }
  let { label, options, values, disabled, onchange }: Props = $props();
</script>

<ChipRow
  {label}
  {options}
  {disabled}
  chosen={values}
  onpress={(pressed) =>
    onchange?.(values.includes(pressed) ? values.filter((value) => value !== pressed) : [...values, pressed])}
/>
