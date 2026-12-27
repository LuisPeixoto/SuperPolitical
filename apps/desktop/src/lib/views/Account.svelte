<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { StoryAnswers } from "../engine/story.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { inWords } from "../stores/story.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { date, portrait } from "../world/text.ts";

  /** What came back, from the first answer to the last one. */
  const m = $derived(i18n.m.circle.account);
  const names = $derived(m.names as Record<string, string>);
  let data = $state.raw<StoryAnswers["account"]>(null);
  $effect(() => {
    circle.follow();
    void ask("account", {}).then((found) => (data = found));
  });
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.sub} />
  {#each data?.chains ?? [] as chain (chain.at(-1)!.event)}
    <Card>
      <ol>
        {#each chain as one, k (one.event)}
          <li class={{ last: k === chain.length - 1 }}>
            <span class="dot">
              {#if one.people[0]}<Portrait
                  person={portrait(one.people[0])}
                  name={one.people[0].name}
                  size={42}
                  silent
                />{/if}
            </span>
            <span class="t-caption muted">{date(one.day)}</span>
            <strong class="t-lead">{inWords(one.title)}</strong>
            <span class="t-base">{inWords(one.said)}</span>
          </li>
        {/each}
      </ol>
    </Card>
  {:else}<Card><EmptyState title={m.none} text={m.noneText} icon="laws" /></Card>{/each}
  <Card>
    <CardTitle title={m.lines} />
    {#each data?.lines ?? [] as line (line.line)}
      <div class="line">
        <strong class="t-lead">{names[line.line] ?? line.line}</strong><span class="t-base muted">
          {date(line.day)}
        </span>
      </div>
    {:else}<p class="t-base muted">{m.noLines}</p>{/each}
  </Card>
</Board>

<style>
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: minmax(200px, 1fr);
    overflow-x: auto;
  }

  li {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding-right: var(--space-20);
  }

  li:not(.last)::before {
    content: "";
    position: absolute;
    left: 54px;
    right: var(--space-8);
    top: 21px;
    border-top: 2px solid var(--line-strong);
  }

  li .t-base {
    color: var(--body);
  }

  .line {
    display: flex;
    justify-content: space-between;
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  p {
    margin: 0;
  }
</style>
