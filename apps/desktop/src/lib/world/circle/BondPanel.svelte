<script lang="ts">
  import type { BondDetails } from "../../engine/story.ts";
  import { fill, i18n } from "../../i18n/index.svelte.ts";
  import { circle } from "../../stores/circle.svelte.ts";
  import { inWords } from "../../stores/story.svelte.ts";
  import Button from "../../ui/Button.svelte";
  import CardTitle from "../../ui/CardTitle.svelte";
  import KeyValues from "../../ui/KeyValues.svelte";
  import { date } from "../text.ts";
  import Face from "./Face.svelte";
  import { debt } from "./words.ts";

  /** What the player and somebody are to each other, with the scenes that made it so. */
  let { bond }: { bond: BondDetails } = $props();
  const g = $derived(i18n.m.circle);
  const m = $derived(g.bond);
</script>

<section>
  <CardTitle title={m.title} note={fill(m.since, { day: date(bond.since) })} small />
  <Face {bond} size={64} />
  <p class="t-base muted">{m.unknown[bond.known]}</p>
  <KeyValues
    height={32}
    rows={[
      ...(bond.wants ? [] : bond.says ? [{ label: m.says, value: g.wants[bond.says] }] : []),
      ...(bond.wants ? [{ label: m.wants, value: g.wants[bond.wants] }] : []),
      ...(bond.hides ? [{ label: m.hides, value: g.hides[bond.hides] }] : []),
      ...(Math.abs(bond.owed) > 4 ? [{ label: bond.owed > 0 ? g.owes : g.youOwe, value: debt(bond.owed) }] : []),
    ]}
  />
  {#if bond.known < 3}
    <Button full busy={circle.busy} onclick={() => circle.do({ tale: "look", person: bond.person.id })}>
      {g.doors.look}
    </Button>
  {/if}
  <CardTitle title={m.scenes} small />
  {#if bond.scenes.length}
    <ol>
      {#each bond.scenes.slice(0, 6) as one (one.event)}
        <li>
          <span class="t-caption muted">{date(one.day)}</span>
          <strong class="t-row">{inWords(one.title)}</strong>
          <span class="t-detail">{inWords(one.said)}</span>
        </li>
      {/each}
    </ol>
  {:else}<p class="t-base muted">{m.none}</p>{/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    padding-top: var(--space-14);
    border-top: 1px solid var(--line);
  }

  p {
    margin: 0;
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }
</style>
