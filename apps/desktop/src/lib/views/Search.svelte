<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { FoundPlace, FoundPerson, PlaceId, SearchResult } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import SearchField from "../ui/SearchField.svelte";
  import { address, people, portrait } from "../world/text.ts";

  /** One search for everything with a name (INT-04). */
  const m = $derived(i18n.m.search);
  type Group = keyof SearchResult;
  const groups: readonly Group[] = ["countries", "regions", "towns", "people"];
  let text = $state("");
  let only = $state<Group | "all">("all");
  let result = $state.raw<SearchResult | null>(null);
  let took = $state(0);
  let chosen = $state.raw<FoundPlace | null>(null);

  $effect(() => {
    const wanted = text.trim();
    const limit = only === "all" ? 5 : 60;
    if (wanted.length < 2) {
      [result, chosen] = [null, null];
      return;
    }
    const later = setTimeout(async () => {
      const begin = performance.now();
      const found = await ask("search", { text: wanted, limit }).catch(() => null);
      if (!found || text.trim() !== wanted) return;
      took = (performance.now() - begin) / 1000;
      result = found;
      chosen = found.countries.rows[0] ?? found.towns.rows[0] ?? found.regions.rows[0] ?? null;
    }, 90);
    return () => clearTimeout(later);
  });

  const count = (group: Group) => result?.[group].count ?? 0;
  const total = $derived(groups.reduce((sum, group) => sum + count(group), 0));
  const shown = $derived(groups.filter((group) => count(group) > 0 && (only === "all" || only === group)));
  const under = (place: FoundPlace) =>
    place.kind === "country" ? "" : [place.regionName, game.countryName(place.country ?? 0)].filter(Boolean).join(", ");
  const role = (person: FoundPerson) =>
    person.office ? fill(i18n.m.person.office, { place: game.name(person.office) }) : game.name(person.country);

  function open(place: PlaceId) {
    game.selected = { kind: place.kind, id: place.id };
    if (place.kind === "town") game.town = place.id;
    location.hash = place.kind === "town" ? `/city/${place.id}` : address(place).slice(1);
  }
</script>

<main>
  <div class="box">
    <h1 class="hidden-text">{m.title}</h1>
    <div class="top">
      <SearchField hero label={m.label} bind:value={text} onenter={() => chosen && open(chosen)} />
      <Button size="large" onclick={() => history.back()}>{i18n.m.ui.close}</Button>
    </div>
    {#if !result}
      <EmptyState title={m.start} text={m.startText}><p class="t-caption muted">{m.pending}</p></EmptyState>
    {:else}
      <div class="row">
        <Chips
          label={m.title}
          options={[
            { value: "all", label: `${m.all} ${format().number(total)}` },
            ...groups.map((group) => ({ value: group, label: `${m[group]} ${format().number(count(group))}` })),
          ]}
          value={only}
          onchange={(value) => (only = value as typeof only)}
        />
        <span class="t-caption muted numbers">{fill(m.in, { seconds: format().number(took, 2) })}</span>
      </div>
      {#if total === 0}
        <EmptyState title={i18n.m.ui.noResults} text={i18n.m.ui.noResultsHint} />
      {:else}
        <div class="results">
          <div class="lists">
            {#each shown as group (group)}
              <section>
                <CardTitle title={m[group]} />
                {#if group === "people"}
                  {#each result.people.rows as person (person.id)}
                    <a class="line" href="#/person/{person.id}">
                      <Portrait person={portrait(person)} name={person.name} silent />
                      <span class="words">
                        <strong class="t-row">{person.name}</strong><span class="t-caption muted">{role(person)}</span>
                      </span>
                      <span class="t-base">{format().plural(i18n.m.character.years, person.age)}</span>
                    </a>
                  {/each}
                {:else}
                  {#each result[group].rows as place (place.id)}
                    <button
                      type="button"
                      class="line"
                      onclick={() =>
                        chosen?.kind === place.kind && chosen.id === place.id ? open(place) : (chosen = place)}
                      ondblclick={() => open(place)}
                    >
                      <span class="words">
                        <strong class="t-row">{game.name(place)}</strong><span class="t-caption muted">
                          {under(place)}
                        </span>
                      </span>
                      <span class="t-base">{fill(m.peopleOf, { count: people(place.people) })}</span>
                    </button>
                  {/each}
                {/if}
              </section>
            {/each}
          </div>
          {#if chosen}
            <aside>
              <div class="map">
                <WorldMap
                  still
                  label={game.name(chosen)}
                  focus={chosen}
                  selected={chosen.kind === "town" ? null : chosen}
                />
              </div>
              <strong class="t-card-title">{game.name(chosen)}</strong>
              <KeyValues rows={[{ label: i18n.m.place.figures.population, value: people(chosen.people) }]} />
              <Button variant="primary" full onclick={() => open(chosen!)}>{m.open}</Button>
            </aside>
          {/if}
        </div>
      {/if}
    {/if}
  </div>
</main>

<style>
  main {
    flex: 1;
    min-width: 0;
    padding: var(--space-40);
    display: flex;
    justify-content: center;
  }

  .box {
    width: min(1400px, 100%);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-figure);
    padding: var(--space-26) var(--space-40);
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
    overflow: hidden;
  }

  .top,
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-14);
  }

  .top > :global(:first-child) {
    flex: 1;
  }

  .results {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: var(--space-40);
  }

  .lists {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-20);
  }

  .line {
    width: 100%;
    border: 0;
    border-top: 1px solid var(--line);
    background: none;
    padding: var(--space-10) var(--space-6);
    display: flex;
    align-items: center;
    gap: var(--space-14);
    text-align: left;
    text-decoration: none;
  }

  .line:hover {
    background: color-mix(in srgb, var(--raised) 55%, transparent);
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  aside {
    width: 480px;
    flex: none;
    align-self: flex-start;
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--space-18);
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  .map {
    position: relative;
    height: 300px;
    border-radius: var(--radius-tile);
    overflow: hidden;
  }

  @media (max-width: 1500px) {
    aside {
      width: 360px;
    }
  }
</style>
