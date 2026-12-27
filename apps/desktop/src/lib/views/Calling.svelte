<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { CallingInfo } from "../engine/ways.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { story } from "../stores/story.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import NoLife from "./NoLife.svelte";
  import { inBoth } from "../world/both.ts";

  /** What the player does with their life: something of every day, a weapon, and what keeps danger away. */
  const m = $derived(i18n.m.ways.calling);
  const f = $derived(format());
  let data = $state.raw<CallingInfo | null>(null);
  /** Nobody lives here: there is a world, and no life in it. */
  let empty = $state(false);
  let changing = $state(false);
  let again = $state(0);
  $effect(() => {
    void [game.day, circle.changed, again];
    void ask("calling", {}).then(
      (found) => ([data, empty] = [found, !found]),
      () => (empty = true),
    );
  });
  const now = $derived(data?.now ?? null);
  const way = $derived(now ? data!.ways[now.way]! : null);
  async function act(tale: Parameters<typeof story.do>[0]) {
    if (await story.do(tale)) changing = false;
    again += 1;
  }
</script>

{#if empty}
  <NoLife />
{:else if !data}
  <Board><Loading lines={8} /></Board>
{:else}
  <Board>
    {#if now && way && !changing}
      <ScreenTitle title={inBoth(way.name)} sub={`${m.rank}: ${inBoth(way.ranks[now.rank]!)}`} />
      <Card>
        <CardTitle title={m.acts} note={data.free ? m.spends : m.late} />
        <div class="grid">
          {#each way.acts as one, at (at)}
            <section>
              <span class="t-detail muted">{[m.day, m.arm, m.peril][at]}</span>
              <strong class="t-card-title">{inBoth(one.name)}</strong>
              <span class="t-base muted grow">
                {now.ready[at] ? f.plural(m.wait, now.ready[at]!) : inBoth(one.hint)}
              </span>
              <Button
                full
                variant={at === 0 ? "soft" : "secondary"}
                busy={story.busy}
                disabled={!data.free || now.ready[at]! > 0}
                onclick={() => act({ tale: "craft", act: at })}
              >
                {inBoth(one.name)}
              </Button>
            </section>
          {/each}
        </div>
      </Card>
      <Card>
        <Meter label={m.name} value={now.name} text="" />
        <Meter label={m.danger} value={now.danger} tone={now.danger > 48 ? "critical" : "warning"} text="" />
      </Card>
    {:else}
      <ScreenTitle title={m.title} sub={m.sub} />
      <div class="grid">
        {#each data.ways as one, at (one.id)}
          <Card>
            <strong class="t-card-title">{inBoth(one.name)}</strong>
            <span class="t-base"><span class="muted">{m.day}:</span> {inBoth(one.acts[0]!.name)}</span>
            <span class="t-base"><span class="muted">{m.arm}:</span> {inBoth(one.arm)}</span>
            <span class="t-base grow"><span class="muted">{m.peril}:</span> {inBoth(one.peril)}</span>
            <Button
              full
              busy={story.busy}
              disabled={now?.way === at || (now?.locked ?? 0) > 0}
              onclick={() => act({ tale: "live", way: at })}
            >
              {m.take}
            </Button>
          </Card>
        {/each}
      </div>
    {/if}
  </Board>
  <Panel width={360} label={m.hard}>
    {#if now && way}
      <CardTitle title={m.next} />
      <p class="t-lead">{way.ranks[now.rank + 1] ? inBoth(way.ranks[now.rank + 1]!) : m.top}</p>
      <Button full onclick={() => (changing = !changing)}>{changing ? inBoth(way.name) : m.change}</Button>
      {#if now.locked}<p class="t-detail muted">{f.plural(m.locked, now.locked)}</p>{/if}
    {/if}
    <CardTitle title={m.hard} />
    <Chips
      label={m.hard}
      options={m.levels.map((label, at) => ({ value: String(at), label }))}
      value={String(data.hard)}
      onchange={(level) => act({ tale: "hard", level: Number(level) })}
    />
    <p class="t-base muted">{m.levelTexts[data.hard]}</p>
  </Panel>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: var(--space-14);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    padding: var(--space-16);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  .grow {
    flex: 1;
  }

  p {
    margin: 0;
  }
</style>
