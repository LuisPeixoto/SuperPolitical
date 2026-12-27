<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { StoryAnswers } from "../engine/story.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format } from "../stores/game.svelte.ts";
  import { inWords } from "../stores/story.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import Going from "../world/circle/Going.svelte";
  import { roleOf } from "../world/circle/words.ts";
  import { likely } from "../world/likely.svelte.ts";
  import { date } from "../world/text.ts";

  /** What the player wants to see done, the ways to it, and what each one costs and leaves behind. */
  const m = $derived(i18n.m.circle.matters);
  const g = $derived(i18n.m.circle);
  let data = $state.raw<StoryAnswers["matters"]>(null);
  let chosen = $state<string | null>(null);
  $effect(() => {
    circle.follow();
    void ask("matters", {}).then((found) => (data = found));
  });
  const one = $derived(data?.openings.find((open) => open.goal.id === chosen) ?? data?.openings[0]);
  const going = $derived(data?.matters.filter((matter) => matter.state === 0) ?? []);
  const over = $derived(data?.matters.filter((matter) => matter.state !== 0) ?? []);
  const full = $derived(going.length >= 3);
  const tones: Tone[] = ["muted", "positive", "muted", "critical", "warning"];
  const hopeTone = (hope: number): Tone => (hope >= 65 ? "positive" : hope >= 40 ? "warning" : "critical");
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.sub}>
    {#if data}<Figure label={m.cost} value={format().number(data.strength)} />{/if}
  </ScreenTitle>
  {#if one}
    <div class="choose" role="tablist" aria-label={m.open}>
      {#each data?.openings ?? [] as open (open.goal.id)}
        <button type="button" role="tab" aria-selected={open === one} onclick={() => (chosen = open.goal.id)}>
          {inWords(open.goal.title)}
        </button>
      {/each}
    </div>
    <Card>
      <div class="goal">
        <div class="words">
          <h2 class="t-title-side">{inWords(one.goal.title)}</h2>
          <p class="t-card-title-small">{inWords(one.goal.text)}</p>
        </div>
        <dl class="t-base">
          <dt class="muted">{m.wins}</dt>
          <dd style:color={tone("positive")}>{inWords(one.goal.wins)}</dd>
          <dt class="muted">{m.loses}</dt>
          <dd style:color={tone("critical")}>{inWords(one.goal.loses)}</dd>
        </dl>
      </div>
      <p class="t-detail" style:color={tone("warning")}>{fill(m.until, { day: date(one.until) })}</p>
      <div class="paths">
        {#each one.paths as path (path.id)}
          <section data-path={path.id}>
            <h3 class="t-card-title">{inWords(path.title)}</h3>
            <p class="t-lead">{inWords(path.text)}</p>
            <dl class="t-base">
              <dt class="muted">{m.works}</dt>
              <dd style:color={tone(hopeTone(path.hope))}>{likely(path.hope)}</dd>
              <dt class="muted">{m.time}</dt>
              <dd>{format().plural(i18n.m.units.days, path.days)}</dd>
              <dt class="muted">{m.cost}</dt>
              <dd>{path.strength}</dd>
              {#if path.keeper}
                <dt class="muted">{m.keeper}</dt>
                <dd>
                  {path.keeper.person.name}<small class="t-detail muted">
                    {roleOf({ ...path.keeper, title: null })}
                  </small>
                </dd>
              {/if}
            </dl>
            <div class="likes">
              {#each path.likes as like (like.group)}
                <Tag text={g.groups[like.group]} tone={like.by > 0 ? "positive" : "critical"} />
              {/each}
            </div>
            <Button
              full
              size="large"
              disabled={full}
              busy={circle.busy}
              title={full ? m.most : undefined}
              onclick={() => circle.do({ tale: "begin", goal: one.goal.id, path: path.id }, m.begun)}
            >
              {m.go}
            </Button>
          </section>
        {/each}
      </div>
      {#if full}<p class="t-base muted">{m.most}</p>{/if}
    </Card>
  {/if}
  <Card>
    <CardTitle title={m.going} />
    {#each going as matter (matter.goal.id + matter.since)}<Going {matter} />{:else}
      <EmptyState title={g.desk.nothing} text={g.desk.nothingText} icon="works" />
    {/each}
  </Card>
  {#if over.length}
    <Card>
      <CardTitle title={m.over} />
      <ul>
        {#each over.slice(0, 8) as matter (matter.goal.id + matter.since)}
          <li>
            <span class="t-row">{inWords(matter.goal.title)}</span>
            <span class="t-detail muted">{matter.ended === null ? "" : date(matter.ended)}</span>
            <Tag text={m.states[matter.state]!} tone={tones[matter.state]} />
          </li>
        {/each}
      </ul>
    </Card>
  {/if}
</Board>

<style>
  .choose {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .choose button {
    height: var(--control);
    padding: 0 var(--space-16);
    font-size: var(--size-lead);
    font-weight: 600;
    color: var(--body);
    background: transparent;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
  }

  .choose [aria-selected="true"] {
    color: var(--ink);
    background: var(--raised);
    border-color: var(--you);
  }

  .goal {
    display: grid;
    grid-template-columns: 1.3fr 1fr;
    gap: var(--space-26);
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .words p {
    font-weight: 400;
    color: var(--body);
  }

  p,
  h2,
  h3 {
    margin: 0;
  }

  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto 1fr;
    align-content: start;
    gap: var(--space-8) var(--space-16);
  }

  dd {
    margin: 0;
    font-weight: 600;
  }

  .paths {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(270px, 1fr));
    gap: var(--space-12);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    padding: var(--space-16);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    background: var(--bg);
  }

  section p {
    font-weight: 400;
    color: var(--body);
    line-height: 1.4;
  }

  section dd {
    text-align: right;
  }

  dd small {
    display: block;
    font-weight: 400;
  }

  .likes {
    margin-top: auto;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-6);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 1fr auto auto;
    align-items: center;
    gap: var(--space-16);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }
</style>
