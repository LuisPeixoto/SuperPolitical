<script lang="ts">
  import type { Snippet } from "svelte";
  import { i18n } from "../i18n/index.svelte.ts";
  import Symbol from "../ui/Symbol.svelte";

  /** The top of the screens that are not part of an open game: new game, character and observer. */
  let { title, sub, children }: { title: string; sub: string; children?: Snippet } = $props();
</script>

<header>
  <a href="#/" aria-label={i18n.m.shell.home}><Symbol size={50} /></a>
  <div>
    <h1 class="t-title">{title}</h1>
    <p class="t-lead muted">{sub}</p>
  </div>
  <div class="side">{@render children?.()}</div>
</header>

<style>
  header {
    flex: none;
    min-height: 92px;
    display: flex;
    align-items: center;
    gap: var(--space-20);
    padding: var(--space-10) var(--space-40);
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }

  a {
    border-radius: var(--radius-pill);
  }

  p {
    font-weight: 400;
  }

  .side {
    margin-left: auto;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-10);
  }
</style>
