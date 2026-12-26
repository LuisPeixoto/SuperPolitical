<script lang="ts">
  import type { PartyInfo } from "../engine/government.ts";
  import { partyShort } from "../stores/power.svelte.ts";
  import { tone } from "../ui/types.ts";
  import { partyTone } from "./power.ts";

  /** The letters of a party on its colour. The name is always beside it, so it says nothing to who only listens. */
  let { party, size = 26 }: { party: PartyInfo; size?: number } = $props();
</script>

<span
  class={["t-caption", { dark: partyTone(party) === "undecided" }]}
  aria-hidden="true"
  style:background={tone(partyTone(party))}
  style:width="{size}px"
  style:height="{size}px"
>
  {partyShort(party.kind)}
</span>

<style>
  span {
    flex: none;
    display: inline-grid;
    place-items: center;
    border-radius: var(--radius-tile);
    color: var(--bg);
    font-weight: 600;
  }

  .dark {
    color: var(--ink);
  }
</style>
