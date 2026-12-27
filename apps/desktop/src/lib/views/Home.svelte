<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { SavedGame } from "../engine/types.ts";
  import relief from "$design/map/base-world.jpg";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import ErrorState from "../ui/ErrorState.svelte";
  import { faceKey } from "../ui/face.ts";
  import KeyValues from "../ui/KeyValues.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Symbol from "../ui/Symbol.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { version } from "../version.ts";
  import { people } from "../world/text.ts";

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
      location.hash = last.about?.mode === "career" ? "/world" : "/observer";
    } catch (error) {
      toasts.show(String((error as Error).message), { tone: "critical" });
    }
    busy = false;
  }
  const age = (one: SavedGame) => Math.floor(((one.day ?? 0) - (one.about?.birth ?? 0)) / 365.25);
</script>

<main>
  <img class="relief" src={relief} alt="" />
  <div class="shade"></div>
  <div class="words">
    <Symbol size={130} />
    <div class="stack">
      <h1 class="t-display-large">{i18n.m.app.name}</h1>
      <p class="t-panel-title motto">{m.motto}</p>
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
        <a href="#/new" class={["t-card-title-small", { main: !last }]}>
          {m.new}<span class="t-base">{m.newHint}</span>
        </a>
        {#if games.length}
          <a href="#/games" class="t-card-title-small">
            {m.open}<span class="t-base">{f.plural(m.saved, games.length)}</span>
          </a>
        {/if}
      {/if}
      {#if game.info}
        <a href="#/scenarios" class="t-card-title-small">{w.scenarios}<span class="t-base">{w.scenariosHint}</span></a>
        <a href="#/shared" class="t-card-title-small">{w.shared}<span class="t-base">{w.sharedHint}</span></a>
      {/if}
      <a href="#/settings" class="t-card-title-small">{m.settings}</a>
      <a href="#/gallery/foundations" class="t-card-title-small">{m.kit}</a>
    </nav>
  </div>
  {#if last?.about}
    {const about = $derived(last.about)}
    <section class="last">
      {#if about.looks}
        <Portrait
          person={faceKey({ looks: about.looks, female: about.female ?? true, age: age(last), seed: 0, you: true })}
          name={about.name ?? ""}
          shape="photo"
          size={150}
          height={184}
          silent
        />
      {/if}
      <div class="stack grow">
        <span class="t-base you">{m.last}</span>
        <strong class="t-panel-title">{about.name ?? m.alone}</strong>
        <span class="t-base">{f.date(asDate(last.day ?? 0))}</span>
        <KeyValues
          rows={[
            ...(about.town ? [{ label: m.born, value: about.town }] : []),
            ...(about.people ? [{ label: m.people, value: people(about.people) }] : []),
          ]}
        />
      </div>
    </section>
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

  .grow {
    flex: 1;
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

  .last {
    position: absolute;
    right: 60px;
    bottom: 60px;
    width: 560px;
    display: flex;
    align-items: center;
    gap: var(--space-18);
    background: var(--overlay);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--space-14);
  }

  .you {
    color: var(--you);
    font-weight: 600;
  }

  .version {
    position: relative;
    padding: 0 var(--space-40) var(--space-26);
    margin-left: var(--space-40);
  }

  @media (max-width: 1500px) {
    .last {
      display: none;
    }
  }
</style>
