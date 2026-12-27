<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { AgesInfo } from "../engine/public.ts";
  import type { EventInfo } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { game } from "../stores/game.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Meter from "../ui/Meter.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { story } from "../world/news.ts";
  import { date } from "../world/text.ts";

  /** What a country tells its children, and what stopped being strange. */
  const m = $derived(i18n.m.public.memory);
  let data = $state.raw<AgesInfo | null>(null);
  let days = $state.raw<Record<number, EventInfo>>({});
  $effect(() => {
    void game.month;
    void ask("ages", { country: game.subject }).then(async (found) => {
      data = found;
      const told = await Promise.all(
        (found?.dates ?? []).map((one) => ask("event", { id: one.event }).catch(() => [])),
      );
      days = Object.fromEntries(told.flatMap(([first]) => (first ? [[first.id, first]] : [])));
    });
  });
  const step = (at: number) => (at < -55 ? 0 : at < -18 ? 1 : at < 18 ? 2 : at < 55 ? 3 : 4);
  const tones: Tone[] = ["critical", "warning", "muted", "positive", "positive"];
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.sub}><CountryPicker /></ScreenTitle>
  <div class="two">
    <Card>
      <CardTitle title={m.customs} />
      <div class="customs">
        {#each data?.customs ?? [] as one (one.id)}
          <Meter
            label={m.names[one.id]}
            value={(one.at + 100) / 2}
            text={m.at[step(one.at)]}
            tone={tones[step(one.at)]}
          />
        {/each}
      </div>
    </Card>
    <Card>
      <CardTitle title={m.dates} />
      {#each data?.dates ?? [] as one (one.event)}
        {const event = $derived(days[one.event])}
        <a href={`#/news/${one.event}`}>
          <span class="t-panel-title year">{new Date(one.day * 864e5).getUTCFullYear()}</span>
          <span class="words">
            <strong class="t-lead">{event ? story(event).title : date(one.day)}</strong>
            <span class="t-base" style:color={tone(one.weight < 0 ? "critical" : "positive")}>
              {(one.weight < 0 ? m.hurts : m.proud)[Math.abs(one.weight) > 30 ? 0 : 1]}
            </span>
          </span>
        </a>
      {:else}<EmptyState title={m.none} icon="news" />{/each}
    </Card>
  </div>
</Board>

<style>
  .two {
    flex: 1;
    display: grid;
    grid-template-columns: 1fr 1.3fr;
    gap: var(--gap-cards);
  }

  .customs {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: space-evenly;
    gap: var(--space-16);
  }

  a {
    display: flex;
    align-items: center;
    gap: var(--space-20);
    padding: var(--space-12) 0;
    border-top: 1px solid var(--line);
    text-decoration: none;
    color: inherit;
  }

  .year {
    width: 70px;
    color: var(--muted);
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }
</style>
