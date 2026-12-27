<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { StoryAnswers } from "../engine/story.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import SegmentedBar from "../ui/SegmentedBar.svelte";
  import Face from "../world/circle/Face.svelte";

  /** The party from the inside: whose delegates they are, when they vote, and how to win some. */
  const m = $derived(i18n.m.circle.inside);
  /** The engine answered. Before that, nothing is only not known yet. */
  let loaded = $state(false);
  let data = $state.raw<StoryAnswers["plots"]>(null);
  $effect(() => {
    circle.follow();
    void ask("plots", {}).then((found) => ([data, loaded] = [found, true]));
  });
  const bond = (key: string) => data?.people.find((one) => one.bond.key === key)?.bond;
  const parts = $derived(
    data
      ? [
          { value: data.party.mine, tone: "you" as const, label: `${m.you} ${data.party.mine}` },
          {
            value: data.party.boss,
            tone: "party-1" as const,
            label: `${bond("boss")?.person.name ?? ""} ${data.party.boss}`,
          },
          {
            value: data.party.rival,
            tone: "warning" as const,
            label: `${bond("rival")?.person.name ?? ""} ${data.party.rival}`,
          },
        ]
      : [],
  );
</script>

<Board>
  {#if !loaded}
    <Loading lines={8} />
  {:else if data}
    <ScreenTitle
      title={format().plural(m.convention, Math.max(0, data.party.convention - (game.day ?? 0)))}
      sub={data.party.runs ? m.runs : m.needs}
    >
      <Button href="#/parties">{m.more}</Button>
    </ScreenTitle>
    <Card>
      <CardTitle title={m.currents} />
      <SegmentedBar label={m.currents} {parts} />
      <Legend items={parts} />
      <div class="who">
        {#each ["boss", "rival", "donor", "aide"] as key (key)}
          {#if bond(key)}<a href={`#/person/${bond(key)!.person.id}`}><Face bond={bond(key)!} size={64} /></a>{/if}
        {/each}
      </div>
    </Card>
    <div class="ways">
      {#each m.ways as title, how (how)}
        <Card>
          <CardTitle {title} />
          <p class="t-lead">{m.texts[how]}</p>
          <Button full size="large" busy={circle.busy} onclick={() => circle.do({ tale: "court", how }, m.done)}>
            {m.go[how]}
          </Button>
        </Card>
      {/each}
    </div>
  {/if}
</Board>

<style>
  .who {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--space-16);
    padding-top: var(--space-14);
  }

  a {
    text-decoration: none;
    color: inherit;
  }

  .ways {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--gap-cards);
  }

  p {
    margin: 0;
    font-weight: 400;
    color: var(--body);
  }
</style>
