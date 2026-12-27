<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { BackInfo } from "../engine/ways.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { game } from "../stores/game.svelte.ts";
  import { inWords } from "../stores/story.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import type { Tone } from "../ui/types.ts";
  import NoLife from "./NoLife.svelte";
  import { inBoth } from "../world/both.ts";
  import { date, portrait } from "../world/text.ts";

  /** Where the player stopped, who is who, and three steps that can be taken now. */
  const m = $derived(i18n.m.ways.back);
  let data = $state.raw<BackInfo | null>(null);
  let empty = $state(false);
  let female = $state(true);
  $effect(() => {
    void game.day;
    void ask("back", {}).then((found) => ([data, empty] = [found, !found]));
    void ask("person", { id: null })
      .then((me) => (female = me.female))
      .catch(() => {});
  });
  const warm: Tone[] = ["critical", "muted", "positive"];
  const steps = $derived.by(() => {
    if (!data) return [];
    const { scene, matter, begin, calling } = data.steps;
    return [
      ...(scene ? [[m.scene, "#/today"]] : []),
      ...(calling ? [[m.calling, "#/calling"]] : []),
      ...(matter ? [[m.matter, "#/matters"]] : []),
      ...(begin ? [[m.begin, "#/matters"]] : []),
      [m.street, "#/street"],
    ].slice(0, 3) as [string, string][];
  });
</script>

{#if empty}
  <NoLife />
{:else}
  <Board>
    <ScreenTitle title={female ? m.title : m.titleMan} sub={data ? date(data.today) : ""}>
      <Button variant="primary" href="#/today">{m.go}</Button>
    </ScreenTitle>
    {#if data}
      <Card>
        <CardTitle title={m.stopped} />
        {#if data.last}
          <strong class="t-card-title">{inWords(data.last.title)}</strong>
          <span class="t-lead">{inWords(data.last.said)}</span>
          <span class="t-detail muted">{date(data.last.day)}</span>
        {:else}<EmptyState title={m.nothing} icon="news" />{/if}
      </Card>
      <div class="pair">
        <Card>
          <CardTitle title={m.owed} />
          {#each data.owed as one (`${one.to.id} ${one.due} ${one.text.en}`)}
            <div class="line">
              <strong class="t-lead">{inBoth(one.text)}</strong><span class="t-base muted">
                {one.to.name}, {date(one.due)}
              </span>
            </div>
          {:else}<p class="t-lead muted">{m.noOwed}</p>{/each}
        </Card>
        <Card>
          <CardTitle title={m.who} />
          {#each data.people as one (one.who.id)}
            <PersonRow
              person={portrait(one.who)}
              name={one.who.name}
              role={one.title ? inBoth(one.title) : ""}
              state={m.warm[one.warm]}
              tone={warm[one.warm]}
            />
          {/each}
        </Card>
      </div>
      <Card>
        <CardTitle title={m.steps} />
        <div class="steps">
          {#each steps as [text, href], at (text)}
            <a {href}>
              <span class="t-detail muted">{m.sizes[at]}</span><strong class="t-card-title-small">{text}</strong>
            </a>
          {/each}
        </div>
      </Card>
    {/if}
  </Board>
{/if}

<style>
  .pair,
  .steps {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--space-14);
  }

  .line {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-8) 0;
    border-top: 1px solid var(--line);
  }

  a {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    padding: var(--space-16);
    color: var(--ink);
    text-decoration: none;
    background: var(--bg);
    border: 2px solid var(--line);
    border-radius: var(--radius-card);
  }

  a:hover {
    border-color: var(--ink);
  }

  p {
    margin: 0;
  }
</style>
