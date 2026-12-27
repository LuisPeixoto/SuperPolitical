<script lang="ts">
  import type { RumourInfo } from "../engine/institutions.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format } from "../stores/game.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import Button from "../ui/Button.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import { told } from "./institutions.ts";
  import { date } from "./text.ts";

  /** What goes round without proof, and what can be done about it. */
  let { rumours, can = false }: { rumours: readonly RumourInfo[]; can?: boolean } = $props();
  const m = $derived(i18n.m.institutions);
  const f = $derived(format());
  const tones = ["warning", "positive", "critical", "muted"] as const;
</script>

{#each rumours.slice(0, 4) as one (one.number)}
  <div>
    <ItemRow
      title={fill(told(institutions.rules?.rumours[one.kind]), { person: one.person?.name ?? "" })}
      text={one.check === null
        ? fill(m.media.shares, { count: f.compact(one.shares) })
        : fill(m.network.checking, { date: date(one.check) })}
      tag={m.media.states[one.state]}
      tone={tones[one.state]}
    />
    {#if can && one.state === 0 && one.check === null}
      <span>
        <Button
          size="small"
          variant="soft"
          busy={institutions.busy}
          onclick={() => institutions.do({ watch: "rumour", number: one.number, how: 0 }, m.network.denied)}
        >
          {m.network.deny}
        </Button>
        <Button
          size="small"
          busy={institutions.busy}
          onclick={() => institutions.do({ watch: "rumour", number: one.number, how: 1 }, m.network.checked)}
        >
          {m.network.check}
        </Button>
      </span>
    {/if}
  </div>
{/each}

<style>
  div {
    border-top: 1px solid var(--line);
    padding: var(--space-10) 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  span {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }
</style>
