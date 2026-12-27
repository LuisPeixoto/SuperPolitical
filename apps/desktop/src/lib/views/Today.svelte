<script lang="ts">
  import { untrack } from "svelte";
  import { ask } from "../engine/client.ts";
  import type { SceneInfo } from "../engine/story.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { story } from "../stores/story.svelte.ts";
  import Button from "../ui/Button.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Board from "../world/day/Board.svelte";
  import End from "../world/day/End.svelte";
  import Scene from "../world/day/Scene.svelte";

  /** The day of the player: three times of the day, one scene at a time, and an end that asks for tomorrow. */
  const m = $derived(i18n.m.play.day);
  let female = $state(true);
  /** The scene is on the screen until its last word was read, even when the engine has already closed it. */
  let scene = $state.raw<SceneInfo | null>(null);

  $effect(() => {
    void game.day;
    if (game.speedNow > 0 || game.pulse.advancing) return;
    untrack(() => void story.load());
  });
  $effect(() => {
    void ask("person", { id: null }).then(
      (me) => (female = me.female),
      () => {},
    );
    void power.load().catch(() => {});
  });
  $effect(() => {
    const now = story.now?.now;
    if (now && untrack(() => scene === null)) scene = now;
  });

  /** The room where this office works. */
  const desk = $derived(
    !power.office
      ? "#/me"
      : power.office.level === "town"
        ? power.office.governs
          ? "#/hall"
          : "#/council"
        : power.office.level === "nation"
          ? "#/cabinet"
          : "#/state",
  );
  /** How large the room of this office is. */
  const rank = $derived(
    !power.office
      ? 0
      : power.office.level === "nation"
        ? 3
        : power.office.governs
          ? power.office.level === "town"
            ? 1
            : 2
          : 0,
  );
  const open = $derived(story.now?.cards.some((card) => card.state === 0) ?? false);
</script>

{#if story.loaded}
  {#if !story.now}
    <main class="nobody">
      <EmptyState main title={m.nobody} text={m.nobodyText}>
        <Button href="#/world">{i18n.m.areas.world}</Button>
      </EmptyState>
    </main>
  {:else if scene}
    <Scene {scene} {rank} tense={story.now.tension > 66} onend={() => (scene = null)} />
  {:else if open}
    <Board now={story.now} {female} {desk} />
  {:else}
    <End now={story.now} {desk} onnext={() => void game.advance("month")} />
  {/if}
{/if}

<style>
  .nobody {
    height: 100%;
    display: grid;
    place-items: center;
  }
</style>
