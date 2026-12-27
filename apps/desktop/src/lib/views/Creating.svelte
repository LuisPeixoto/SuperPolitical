<script lang="ts">
  import { onMount } from "svelte";
  import relief from "$design/map/base-world.jpg";
  import { ask } from "../engine/client.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { draft } from "../stores/draft.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import ErrorState from "../ui/ErrorState.svelte";
  import Symbol from "../ui/Symbol.svelte";
  import { tone, type Tone } from "../ui/types.ts";

  /** The new world, step by step, as the engine makes it. The numbers appear when they are true. */
  const m = $derived(i18n.m.creating);
  let problem = $state("");
  let done = $state(false);
  const STEPS = 4;
  const step = $derived(done ? STEPS + 1 : (game.pulse.creating ?? 1));
  const f = $derived(format());

  onMount(async () => {
    const player = draft.character();
    if (draft.mode === "career" && !player) return void (location.hash = "/new");
    const free = draft.mode === "sandbox";
    try {
      await game.act("create", {
        seed: draft.seed,
        start: draft.start,
        player,
        forward: draft.forward,
        free,
        base: draft.base,
        scenario: draft.scenario,
      });
      // How this life is lived is a decision of its first day, as any other one.
      const { way, hard, opening } = draft;
      if (player && way !== null) await ask("tale", { tale: "live", way });
      if (player && hard !== 1) await ask("tale", { tale: "hard", level: hard });
      if (player && opening !== null) await ask("tale", { tale: "open", start: opening });
      done = true;
      const observer = player === null;
      if (draft.country !== null) game.country = draft.country;
      if (draft.town !== null && !observer) [game.town, game.selected] = [draft.town, { kind: "town", id: draft.town }];
      draft.again();
      // A moment to read the last number.
      setTimeout(() => (location.hash = free ? "/sandbox" : observer ? "/observer" : "/today"), 700);
    } catch (error) {
      problem = (error as Error).message;
    }
  });

  const progress = (ready: number, word: string): [string, Tone] =>
    step > ready ? [word, "positive"] : step === ready ? [m.working, "you"] : [m.queue, "muted"];
  const cards = $derived(
    game.info
      ? [
          { label: m.countries, value: f.number(game.info.countries.length), state: progress(1, m.ready) },
          { label: m.towns, value: f.compact(game.info.towns, 0), state: progress(2, m.ready) },
          { label: m.places, value: f.compact(game.info.places, 0), state: progress(2, m.ready) },
          {
            label: m.people,
            value: fill(m.billion, { value: f.number(game.info.people / 1e9, 1) }),
            state: progress(3, m.closed),
          },
        ]
      : [],
  );
</script>

<main>
  <img src={relief} alt="" />
  <div class="shade"></div>
  <div class="words">
    <Symbol size={140} />
    <h1 class="t-display">{m.title}</h1>
    {#if problem}
      <ErrorState title={m.failed} text={problem} />
      <Button href="#/new">{i18n.m.newGame.back}</Button>
    {:else}
      <div
        class="bar"
        role="progressbar"
        aria-label={m.title}
        aria-valuemin="0"
        aria-valuemax={STEPS}
        aria-valuenow={Math.min(STEPS, step)}
      >
        <span style:width="{(Math.min(STEPS, step) / STEPS) * 100}%"></span>
      </div>
      <p class="t-control-large" aria-live="polite">{m.steps[Math.min(STEPS, step) - 1]}</p>
    {/if}
    <ul>
      {#each cards as card (card.label)}
        <li>
          <span class="t-caption muted">{card.label}</span>
          <strong class="t-panel-title numbers">{card.value}</strong>
          <span class="t-base" style:color={tone(card.state[1])}>{card.state[0]}</span>
        </li>
      {/each}
    </ul>
    <p class="t-lead body">{m.tip}</p>
  </div>
</main>

<style>
  main {
    position: relative;
    flex: 1;
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  img,
  .shade {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .shade {
    background: color-mix(in srgb, var(--bg) 62%, transparent);
  }

  .words {
    position: relative;
    width: min(1180px, calc(100% - 80px));
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-20);
    text-align: center;
  }

  .bar {
    width: min(760px, 100%);
    height: var(--bar-large);
    border-radius: var(--radius-pill);
    background: var(--raised);
    overflow: hidden;
  }

  .bar span {
    display: block;
    height: 100%;
    border-radius: var(--radius-pill);
    background: var(--you);
    transition: width var(--motion-slow) var(--easing);
  }

  ul {
    width: 100%;
    margin-top: var(--space-40);
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--gap-cards);
    text-align: left;
  }

  li {
    background: var(--overlay);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--space-16) var(--space-18);
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .body {
    font-weight: 400;
  }
</style>
