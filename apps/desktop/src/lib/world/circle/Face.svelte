<script lang="ts">
  import type { BondInfo } from "../../engine/story.ts";
  import { chances } from "../likely.svelte.ts";
  import { faceOf } from "../../stores/story.svelte.ts";
  import Portrait from "../../ui/Portrait.svelte";
  import { tone } from "../../ui/types.ts";
  import { feeling, roleOf, warmthMoods, warmthTones } from "./words.ts";

  /** Somebody of the circle: the face says how they feel before any word does. */
  let { bond, size = 56, note }: { bond: BondInfo; size?: number; note?: string } = $props();
  const picture = $derived(
    faceOf(
      { as: "", person: bond.person, key: bond.key, known: bond.known, title: bond.title },
      warmthMoods[bond.warmth],
    ),
  );
</script>

<span class="one" data-exact={chances.exact || undefined}>
  <Portrait person={picture} name={bond.person.name} {size} silent />
  <span class="words">
    <strong class="t-lead">{bond.person.name}</strong>
    <span class="t-detail muted">{roleOf(bond)}</span>
    <span class="t-detail" style:color={tone(warmthTones[bond.warmth]!)}>{note ?? feeling(bond)}</span>
  </span>
</span>

<style>
  .one {
    display: flex;
    align-items: center;
    gap: var(--space-12);
    min-width: 0;
    text-align: left;
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }
</style>
