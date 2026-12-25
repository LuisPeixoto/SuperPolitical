<script lang="ts">
  import type { Leader } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format } from "../stores/game.svelte.ts";
  import Portrait from "../ui/Portrait.svelte";
  import { date, portrait } from "./text.ts";

  /** Who governs a place. It opens the dossier. */
  let { leader, title, large = false }: { leader: Leader | null; title: string; large?: boolean } = $props();
  const m = $derived(i18n.m.place);
</script>

{#if leader}
  <a href="#/person/{leader.person.id}" class={{ large }}>
    <Portrait
      person={portrait(leader.person)}
      name={leader.person.name}
      shape="photo"
      size={large ? 104 : 64}
      height={large ? 124 : 76}
      silent
    />
    <span class="words">
      <span class="t-caption muted">{title}</span>
      <strong class={large ? "t-card-title" : "t-row"}>{leader.person.name}</strong>
      <span class="t-detail">{format().plural(i18n.m.character.years, leader.person.age)}</span>
      <span class="t-caption muted">{fill(m.since, { date: date(leader.since) })}</span>
      <span class="t-caption muted">
        {leader.terms === 0 ? m.finishing : format().plural(m.term, leader.terms)}
      </span>
    </span>
  </a>
{:else}
  <p class="t-detail muted">{m.nobody}</p>
{/if}

<style>
  a {
    display: flex;
    align-items: center;
    gap: var(--space-12);
    text-decoration: none;
    border-radius: var(--radius-field);
    min-width: 0;
  }

  a:hover strong {
    text-decoration: underline;
  }

  .large {
    gap: var(--space-14);
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }
</style>
