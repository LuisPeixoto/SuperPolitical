<script lang="ts">
  import type { PlaceDetails, VoteRule } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import { format } from "../stores/game.svelte.ts";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import { date } from "./text.ts";

  /** When each office is disputed, by which rule, and how that rule is known. */
  let { calendar }: { calendar: PlaceDetails["calendar"] } = $props();
  const m = $derived(i18n.m.place);
  const rows = $derived(
    (["head", "legislature", "region", "town"] as const).flatMap((name) =>
      calendar[name] ? [[name, calendar[name]] as const] : [],
    ),
  );
  const tones: Record<VoteRule["confidence"], Tone> = {
    official: "positive",
    estimated: "warning",
    generated: "party-1",
  };
  const rule = (vote: VoteRule) =>
    `${format().plural(m.every, vote.every ?? 1)}, ${vote.limit ? format().plural(m.limit, vote.limit) : m.noLimit}`;
</script>

<ul>
  {#each rows as [name, vote] (name)}
    <li>
      <div class="row">
        <span class="t-row">{m.votes[name]}</span><Tag text={m.rule[vote.confidence]} tone={tones[vote.confidence]} />
      </div>
      {#if vote.next === null}
        <span class="t-detail muted">{m.noVote}</span>
      {:else}
        <strong class="t-lead">{date(vote.next)}</strong>
        <span class="t-caption muted">{rule(vote)}</span>
      {/if}
    </li>
  {/each}
</ul>

<style>
  li {
    border-top: 1px solid var(--line);
    padding: var(--space-10) 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-8);
  }
</style>
