<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { EventInfo, Subject } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import CauseChain from "../ui/CauseChain.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Icon from "../ui/Icon.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone } from "../ui/types.ts";
  import { point, story } from "../world/news.ts";
  import { address, ago, date, portrait } from "../world/text.ts";

  /** The news of the world. Each story is an event of the record, and opens the chain of what led to it (MID-01). */
  let { event: chosen = null }: { event?: number | null } = $props();
  const m = $derived(i18n.m.news);
  type Filter = Subject | "all";
  const filters: readonly Filter[] = ["all", "elections", "offices", "deaths", "parliaments", "years"];
  let filter = $state<Filter>("all");
  let events = $state.raw<EventInfo[]>([]);
  let more = $state(false);
  let chain = $state.raw<EventInfo[]>([]);
  const PAGE = 30;

  const followEvents = follow<EventInfo[]>((found) => {
    // Pages already open stay below the new ones.
    const last = found.at(-1)?.id ?? 0;
    const kept = events.filter((event) => event.id < last && matches(event));
    events = [...found, ...kept];
    more = found.length === PAGE;
  });
  $effect(() => {
    void game.latest;
    const only = wanted(filter);
    followEvents(filter, () => ask("events", { limit: PAGE, only }));
  });
  const kinds: Record<Subject, number> = { elections: 2, offices: 3, deaths: 4, years: 5, parliaments: 6 };
  // Two hundred countries close their accounts on the same day: that news has a page of its own.
  const news: Subject[] = ["elections", "offices", "deaths", "parliaments"];
  const wanted = (value: Filter): Subject[] => (value === "all" ? news : [value]);
  const matches = (event: EventInfo) => wanted(filter).some((subject) => kinds[subject] === event.kind);

  function change(value: Filter) {
    events = [];
    filter = value;
  }
  async function older() {
    const found = await ask("events", { limit: PAGE, only: wanted(filter), before: events.at(-1)?.id ?? null });
    events = [...events, ...found];
    more = found.length === PAGE;
  }

  const open = $derived(chosen ?? events.find((event) => event.kind !== 1)?.id ?? null);
  $effect(() => {
    const id = open;
    if (id === null) return void (chain = []);
    let old = false;
    void ask("event", { id })
      .then((found) => !old && (chain = found))
      .catch(() => !old && (chain = []));
    return () => (old = true);
  });
  const event = $derived(chain[0]);
  const told = $derived(event && story(event, chain[1]));
  const where = $derived(event ? point(event) : undefined);
  const mark = $derived(
    event && told && where
      ? [
          {
            key: event.id,
            longitude: where[0],
            latitude: where[1],
            icon: told.icon,
            tone: told.tone,
            label: told.title,
          },
        ]
      : [],
  );
  const persons = $derived(event ? [event.person, event.left].filter((one) => one !== null) : []);
</script>

<section class="stories">
  <ScreenTitle title={m.title} sub={m.sub} />
  <Chips
    label={m.title}
    options={filters.map((value) => ({ value, label: m.filters[value] }))}
    value={filter}
    onchange={change}
  />
  {#if events.length === 0}
    <EmptyState icon="news" title={m.empty} text={m.emptyText} />
  {:else}
    <ul>
      {#each events as one (one.id)}
        {const text = $derived(story(one))}
        <li>
          <a href="#/news/{one.id}" aria-current={one.id === open ? "true" : undefined}>
            {#if one.person}
              <Portrait
                person={portrait(one.person)}
                name={one.person.name}
                shape="photo"
                size={72}
                height={84}
                silent
              />
            {:else}
              <span class="icon" style:color={tone(text.tone)}><Icon name={text.icon} size={34} /></span>
            {/if}
            <span class="words">
              <strong class="t-card-title-small">{text.title}</strong>
              <span class="t-detail body">{text.text}</span>
              <span class="t-caption muted">{date(one.day)}, {ago(one.day)}</span>
            </span>
          </a>
        </li>
      {/each}
    </ul>
    {#if more}<Button onclick={older}>{m.more}</Button>{/if}
  {/if}
  <p class="t-caption muted">{m.templates}</p>
</section>
<section class="open">
  {#if event && told}
    <div>
      <h2 class="t-title">{told.title}</h2>
      <p class="t-lead body plain">{told.text}</p>
      <p class="t-base muted">{date(event.day)}, {ago(event.day)}</p>
    </div>
    <div class="map">
      <WorldMap
        still
        label={m.where}
        marks={mark}
        selected={event.place && event.place.kind !== "town" ? event.place : null}
      />
    </div>
    <Card>
      <CardTitle title={m.why} note={format().plural(m.chain, chain.length)} />
      <CauseChain
        label={m.why}
        causes={[...chain]
          .slice(0, 6)
          .reverse()
          .map((one, i, all) => {
            const { title, icon, tone: color } = story(one, all[i - 1]);
            return { icon, text: `${title} (${date(one.day)})`, tone: color };
          })}
      />
    </Card>
    <div class="who">
      {#each persons as person (person.id)}
        <a href="#/person/{person.id}">
          <PersonRow
            person={portrait(person)}
            name={person.name}
            role={format().plural(i18n.m.character.years, person.age)}
            note={i18n.m.place.dossier}
          />
        </a>
      {/each}
      {#if event.place && event.place.kind !== "region"}
        <Button href={address(event.place)}>{i18n.m.place.onMap}</Button>
      {/if}
    </div>
  {:else}
    <EmptyState icon="news" title={m.why} text={m.choose} />
  {/if}
</section>

<style>
  section {
    padding: var(--page-padding);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .stories {
    flex: 5 1 0;
    min-width: 0;
    border-right: 1px solid var(--line);
  }

  .open {
    flex: 6 1 0;
    min-width: 0;
  }

  li {
    border-top: 1px solid var(--line);
  }

  li a {
    display: flex;
    align-items: center;
    gap: var(--space-14);
    padding: var(--space-12) var(--space-10);
    text-decoration: none;
    border-radius: var(--radius-tile);
  }

  li a:hover {
    background: color-mix(in srgb, var(--raised) 45%, transparent);
  }

  li a[aria-current] {
    background: var(--raised);
  }

  .icon {
    width: 72px;
    height: 64px;
    flex: none;
    border-radius: var(--radius-tile);
    background: var(--panel);
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .plain {
    font-weight: 400;
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }

  .map {
    position: relative;
    flex: 1;
    min-height: 260px;
    border-radius: var(--radius-card);
    overflow: hidden;
  }

  .who {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-20);
  }

  .who a {
    text-decoration: none;
  }
</style>
