<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { BondInfo, StoryAnswers } from "../engine/story.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { chances } from "../world/likely.svelte.ts";
  import Face from "../world/circle/Face.svelte";

  let data = $state.raw<StoryAnswers["circle"]>(null);
  $effect(() => {
    circle.follow();
    void ask("circle", { exact: chances.exact }).then((found) => (data = found));
  });
  const order = (people: BondInfo[]) => [...people].sort((a, b) => b.lived - a.lived || b.warmth - a.warmth);
</script>

<Board>
  <ScreenTitle title={i18n.m.circle.nav.people} />
  <ul>
    {#each order(data?.people ?? []) as bond (bond.person.id)}
      <li><a href={`#/person/${bond.person.id}`}><Face {bond} size={92} /></a></li>
    {/each}
  </ul>
</Board>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(330px, 1fr));
    gap: var(--gap-cards);
  }

  a {
    display: block;
    padding: var(--card-padding);
    text-decoration: none;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  a:hover {
    border-color: var(--ink);
  }
</style>
