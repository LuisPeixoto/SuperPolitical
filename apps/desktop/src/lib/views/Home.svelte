<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { SavedGame } from "../engine/types.ts";
  import relief from "$design/map/base-world.jpg";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import ErrorState from "../ui/ErrorState.svelte";
  import { faceKey, facePicture } from "../ui/face.ts";
  import { faceOf, inWords } from "../stores/story.svelte.ts";
  import Symbol from "../ui/Symbol.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { version } from "../version.ts";

  /** The first window: go on, begin, open and leave. Behind it, the planet. */
  const m = $derived(i18n.m.menu);
  const w = $derived(i18n.m.expansion.menu);
  let games = $state.raw<SavedGame[]>([]);
  let busy = $state(false);
  const good = $derived(games.filter((one) => !one.problem));
  const last = $derived(good[0]);
  const f = $derived(format());

  $effect(() => {
    if (!game.info) return;
    void ask("games", {})
      .then((found) => (games = found))
      .catch(() => {});
  });

  async function go() {
    if (!last) return;
    busy = true;
    try {
      if (game.id !== last.id) await game.act("open", { id: last.id });
      location.hash =
        last.about?.mode === "career" ? (Date.now() / 1000 - last.when > 8 * 3600 ? "/back" : "/today") : "/observer";
    } catch (error) {
      toasts.show(String((error as Error).message), { tone: "critical" });
    }
    busy = false;
  }
  /** What was left open the last time, and whoever is waiting. Without it, the player as they were. */
  const hook = $derived(last?.about?.hook ? inWords(last.about.hook) : last ? i18n.m.play.home.back : null);
  const face = $derived(last?.about?.who?.person ?? (last?.about?.looks ? { name: last.about.name ?? "" } : null));
  const picture = $derived.by(() => {
    const about = last?.about;
    if (!about) return undefined;
    if (about.who?.person) return facePicture(faceOf(about.who, "curious", true), 900);
    if (!about.looks) return undefined;
    return facePicture(
      faceKey({ looks: about.looks, female: about.female ?? true, age: age(last), seed: 0, bare: true }),
      900,
    );
  });
  const age = (one: SavedGame) => Math.floor(((one.day ?? 0) - (one.about?.birth ?? 0)) / 365.25);
</script>

<main>
  <img class="relief" src={relief} alt="" />
  <div class="shade"></div>
  <div class="words">
    <Symbol size={130} />
    <div class="stack">
      <h1 class="t-display-large">{i18n.m.app.name}</h1>
      <p class="t-panel-title motto">{hook ?? i18n.m.play.home.begin}</p>
    </div>
    {#if !game.info}
      <ErrorState title={m.noEngine} text={m.noEngineText} />
    {/if}
    <nav aria-label={i18n.m.shell.main}>
      {#if last}
        <button type="button" class="main t-card-title-small" onclick={go} disabled={busy}>
          {m.continue}<span class="t-base">{last.about?.name ?? m.alone}</span>
        </button>
      {/if}
      {#if game.info}
        <a href="#/new" class={["t-card-title-small", { main: !last }]}>{m.new}</a>
        {#if games.length}
          <a href="#/games" class="t-card-title-small">
            {m.open}<span class="t-base">{f.plural(m.saved, games.length)}</span>
          </a>
        {/if}
        <a href="#/workshop" class="t-card-title-small">{i18n.m.ways.nav.workshop}</a>
        <a href="#/shared" class="t-card-title-small">{w.shared}</a>
      {/if}
      <a href="#/settings" class="t-card-title-small">{m.settings}</a>
    </nav>
  </div>
  {#if picture}
    <img class="who" src={picture} alt={face?.name} />
  {/if}
  <p class="t-detail muted version">{fill(m.footer, { version })}</p>
</main>

<style>
  main {
    position: relative;
    height: 100%;
    overflow: hidden auto;
    display: flex;
    flex-direction: column;
  }

  .relief,
  .shade {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .shade {
    background: linear-gradient(
      90deg,
      var(--bg) 0,
      color-mix(in srgb, var(--bg) 93%, transparent) 30%,
      color-mix(in srgb, var(--bg) 20%, transparent) 75%
    );
  }

  .words {
    position: relative;
    margin: auto 0;
    padding: var(--space-26) var(--space-40);
    margin-left: var(--space-40);
    max-width: 900px;
    display: flex;
    flex-direction: column;
    gap: var(--space-26);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-width: 0;
  }

  .motto {
    font-weight: 400;
    letter-spacing: 0;
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    max-width: 470px;
  }

  nav a,
  nav button {
    min-height: 62px;
    border: 1px solid var(--line);
    border-radius: var(--radius-pill);
    background: color-mix(in srgb, var(--panel) 80%, transparent);
    color: var(--ink);
    padding: var(--space-8) var(--space-20);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-14);
    text-decoration: none;
    text-align: left;
  }

  nav a:hover,
  nav button:hover {
    border-color: var(--line-strong);
  }

  nav .main {
    background: var(--you);
    border-color: var(--you);
    color: var(--bg);
  }

  nav span {
    font-weight: 400;
    letter-spacing: 0;
  }

  .who {
    position: absolute;
    right: 6%;
    bottom: 0;
    height: 88%;
  }

  .version {
    position: relative;
    padding: 0 var(--space-40) var(--space-26);
    margin-left: var(--space-40);
  }
</style>
