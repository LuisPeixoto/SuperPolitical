<script lang="ts">
  import type { IndicatorName, Told } from "../engine/types.ts";
  import Figure from "../ui/Figure.svelte";
  import { changeOf, changeTone, valueOf, type AnyIndicator } from "./economy.ts";

  /** A number of a country that opens to say what it is made of (INT-05). */
  let {
    name,
    label,
    told,
    currency,
    opens,
    note,
    size = "normal",
  }: {
    name: AnyIndicator;
    label: string;
    told: Told;
    currency: string;
    opens?: IndicatorName;
    note?: string;
    size?: "normal" | "small";
  } = $props();
</script>

<Figure
  {label}
  value={valueOf(name, told.value, currency)}
  change={note ?? changeOf(name, told)}
  changeTone={note ? "muted" : changeTone(name, told.change)}
  {size}
  onopen={opens ? () => (location.hash = `/indicator/${opens}`) : undefined}
/>
