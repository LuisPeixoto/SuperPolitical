<script lang="ts">
  import relief from "$design/map/base-world.jpg";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Symbol from "../ui/Symbol.svelte";
  import { version } from "../version.ts";

  const m = $derived(i18n.m);
</script>

<main>
  <img class="relief" src={relief} alt="" />
  <div class="shade"></div>
  <div class="words">
    <Symbol size={130} />
    <h1 class="t-display-large">{m.app.name}</h1>
    <div class="stack">
      <strong class="t-panel-title">{m.soon.title}</strong>
      <p class="t-control-large body">{m.soon.text}</p>
    </div>
    <nav aria-label={m.shell.main}>
      <Button variant="primary" size="hero" href="#/gallery/foundations">{m.gallery.open}</Button>
      <Button size="hero" href="#/settings">{m.settings.title}</Button>
    </nav>
  </div>
  <p class="t-detail muted version">{fill(m.settings.version, { version })}</p>
</main>

<style>
  main {
    position: relative;
    height: 100%;
    overflow: hidden;
  }

  .relief {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .shade {
    position: absolute;
    inset: 0;
    background: linear-gradient(
      90deg,
      var(--bg) 0,
      color-mix(in srgb, var(--bg) 93%, transparent) 30%,
      color-mix(in srgb, var(--bg) 20%, transparent) 75%
    );
  }

  .words {
    position: absolute;
    left: 80px;
    top: 50%;
    transform: translateY(-50%);
    width: 860px;
    max-width: calc(100% - 160px);
    display: flex;
    flex-direction: column;
    gap: var(--space-26);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .body {
    font-weight: 400;
    max-width: 520px;
  }

  nav {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-10);
  }

  .version {
    position: absolute;
    left: 80px;
    bottom: 34px;
  }
</style>
