<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { FoundPlace } from "../engine/types.ts";
  import { game } from "../stores/game.svelte.ts";
  import SearchField from "../ui/SearchField.svelte";

  /** Finds a city of the real world by its name, also before there is a game. */
  interface Props {
    label: string;
    onpick: (place: FoundPlace) => void;
    /** Only the cities of this country, and its largest ones before anything is written. */
    country?: number;
    region?: number;
    /** The list takes its own space, for where it would be cut, such as a dialog. */
    inside?: boolean;
    chosen?: number;
  }
  let { label, onpick, country, region, inside = false, chosen }: Props = $props();
  let text = $state("");
  let rows = $state.raw<FoundPlace[]>([]);

  $effect(() => {
    const wanted = text.trim();
    if (wanted.length < 2 && country === undefined && region === undefined) {
      rows = [];
      return;
    }
    const later = setTimeout(async () => {
      const found = await ask("cities", { text: wanted, limit: 7, country, region }).catch(() => null);
      if (found && text.trim() === wanted) rows = found.rows;
    }, 120);
    return () => clearTimeout(later);
  });
  function pick(place: FoundPlace) {
    if (!inside) text = "";
    onpick(place);
  }
</script>

<div class="search">
  <SearchField {label} bind:value={text} onenter={() => rows[0] && pick(rows[0])} />
  {#if rows.length}
    <ul class={{ inside }}>
      {#each rows as row (row.id)}
        <li>
          <button type="button" aria-pressed={inside ? row.id === chosen : undefined} onclick={() => pick(row)}>
            <strong class="t-row">{row.name}</strong>
            <span class="t-caption muted">{row.regionName}, {game.countryName(row.country ?? 0)}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .search {
    position: relative;
  }

  ul {
    position: absolute;
    z-index: 5;
    top: calc(100% + 6px);
    left: 0;
    right: 0;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-nav);
    padding: var(--space-6);
  }

  ul.inside {
    position: static;
    margin-top: var(--space-8);
  }

  button[aria-pressed="true"] {
    background: var(--raised);
  }

  button {
    width: 100%;
    border: 0;
    border-radius: var(--radius-tile);
    background: none;
    padding: var(--space-8) var(--space-10);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    text-align: left;
  }

  button:hover {
    background: var(--raised);
  }
</style>
