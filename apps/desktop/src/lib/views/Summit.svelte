<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PlanetInfo } from "../engine/far.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { decideFar } from "../stores/far.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { inBoth } from "../world/both.ts";
  import { likely } from "../world/likely.svelte.ts";
  import { portrait } from "../world/text.ts";

  /** A table of many countries, in rounds. Each round is one thing said, and everybody is more tired after it. */
  const m = $derived(i18n.m.far.summit);
  const f = $derived(format());
  let data = $state.raw<PlanetInfo | null>(null);
  let picked = $state(0);
  $effect(() => {
    void [game.month, circle.changed];
    void ask("planet", { country: game.subject }).then((found) => (data = found));
  });
  const moods: Tone[] = ["critical", "muted", "warning", "positive"];
</script>

{#if !data}
  <Board><Loading lines={8} /></Board>
{:else if !data.summit || data.summit.state !== 0}
  {const now = $derived(data)}
  <Board>
    <ScreenTitle title={m.none} sub={m.noneText} />
    {#if now.summit}<Card><strong class="t-card-title">{m.last[now.summit.state]}</strong></Card>{/if}
    <div class="grid">
      {#each now.themes as one, theme (theme)}
        <Card>
          <strong class="t-card-title">{inBoth(one)}</strong>
          <Button full disabled={!now.head} busy={circle.busy} onclick={() => decideFar({ planet: "summit", theme })}>
            {m.call}, {fill(i18n.m.far.strength, { value: 12 })}
          </Button>
        </Card>
      {/each}
    </div>
  </Board>
{:else}
  {const now = $derived(data.summit)}
  {const guest = $derived(now.guests[Math.min(picked, now.guests.length - 1)])}
  <Board>
    <ScreenTitle title={fill(m.title, { theme: inBoth(data.themes[now.theme]!) })} sub={m.last[0]}>
      <Figure label={m.round} value={`${now.round + 1}/7`} />
      <Figure label={m.closed} value={`${now.clauses.filter((one) => one.closed).length}/6`} />
    </ScreenTitle>
    <div class="table">
      {#each now.guests as one, id (one.country.id)}
        <button
          type="button"
          class={{ picked: id === picked }}
          aria-pressed={id === picked}
          onclick={() => (picked = id)}
        >
          {#if one.who}<Portrait person={portrait(one.who)} name={one.who.name} size={84} silent />{/if}
          <strong class="t-lead">{game.name(one.country)}</strong>
          <span class="t-detail" style:color={tone(moods[one.mood]!)}>{m.moods[one.mood]}</span>
          <span class="t-caption muted">{fill(m.wants, { clause: inBoth(now.clauses[one.wants]!.text) })}</span>
        </button>
      {/each}
    </div>
    <Card>
      <CardTitle title={guest ? game.name(guest.country) : m.pick} />
      <div class="grid">
        {#each m.speak as text, how (how)}
          <section>
            <strong class="t-card-title-small">{text}</strong><span class="t-detail muted">{m.speakTexts[how]}</span>
            <Button
              full
              disabled={!data.head}
              busy={circle.busy}
              onclick={() => decideFar({ planet: "speak", how, about: picked })}
            >
              {fill(i18n.m.far.strength, { value: [4, 1, 1][how]! })}
            </Button>
          </section>
        {/each}
      </div>
    </Card>
  </Board>
  <Panel width={420} label={m.clauses}>
    <CardTitle title={m.clauses} />
    {#each now.clauses as one, about (about)}
      <div class="clause">
        <strong class="t-lead">{inBoth(one.text)}</strong>
        {#if one.closed}<span class="t-base" style:color={tone("positive")}>{m.done}</span>
        {:else}
          <span class="t-base muted">{likely(one.hope)}</span>
          <Button
            size="small"
            disabled={!data.head}
            busy={circle.busy}
            onclick={() => decideFar({ planet: "speak", how: 3, about })}
          >
            {m.close}
          </Button>
        {/if}
      </div>
    {/each}
    <Button full disabled={!data.head} busy={circle.busy} onclick={() => decideFar({ planet: "leave" })}>
      {m.leave}
    </Button>
    <p class="t-detail muted">{f.plural(i18n.m.far.rounds, 7 - now.round)}</p>
  </Panel>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
    gap: var(--space-12);
  }

  .table {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: var(--space-10);
  }

  .table button {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    align-items: center;
    padding: var(--space-14) var(--space-8);
    text-align: center;
    color: var(--ink);
    background: var(--panel);
    border: 2px solid var(--line);
    border-radius: var(--radius-card);
  }

  .table .picked {
    border-color: var(--you);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .clause {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: var(--space-6);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  .clause strong {
    grid-column: 1 / -1;
  }

  p {
    margin: 0;
  }
</style>
