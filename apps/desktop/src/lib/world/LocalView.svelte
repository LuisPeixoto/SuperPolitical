<script lang="ts">
  import type { Snippet } from "svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { LocalsDetails } from "../engine/government.ts";
  import { game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Loading from "../ui/Loading.svelte";

  /** The government of a region or of a city: it asks the engine and follows the months. */
  let { kind, id, children }: { kind: "region" | "town"; id: number; children: Snippet<[LocalsDetails]> } = $props();
  let data = $state.raw<{ key: string; answer: LocalsDetails } | null>(null);
  const key = $derived(`${kind} ${id}`);
  const followLocal = follow<{ key: string; answer: LocalsDetails }>((found) => (data = found));
  $effect(() => {
    void [game.month, power.changed];
    const [asked, question] = [key, { kind, id }];
    followLocal(asked, async () => ({ key: asked, answer: await ask("locals", question) }));
  });
</script>

{#if data?.key === key}{@render children(data.answer)}{:else}<div><Loading lines={8} /></div>{/if}

<style>
  div {
    flex: 1;
    padding: var(--page-padding);
  }
</style>
