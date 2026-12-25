<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";
  import Icon from "../ui/Icon.svelte";
  import type { Section } from "./types.ts";

  let { sections, section, searchHref }: { sections: readonly Section[]; section: string; searchHref?: string } =
    $props();
</script>

<div class="strip">
  <!-- Many sections in a narrow window scroll sideways, so the list can be reached by the keyboard. -->
  <nav aria-label={i18n.m.shell.sections}>
    {#each sections as one (one.href)}
      <a href={one.href} class="t-base" aria-current={one.href === section ? "page" : undefined}>{one.label}</a>
    {/each}
  </nav>
  {#if searchHref}<search>
      <a class="search t-base" href={searchHref}>
        <Icon name="search" size={18} />{i18n.m.shell.search}
      </a>
    </search>{/if}
</div>

<style>
  .strip {
    height: var(--subnav);
    flex: none;
    display: flex;
    align-items: stretch;
    justify-content: space-between;
    gap: var(--space-26);
    padding: 0 var(--space-26) 0 calc(var(--rail) + 22px);
    border-bottom: 1px solid var(--line);
  }

  nav {
    display: flex;
    align-items: stretch;
    gap: var(--space-26);
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
  }

  a {
    display: flex;
    align-items: center;
    color: var(--muted);
    text-decoration: none;
    white-space: nowrap;
    border: 3px solid transparent;
    border-width: 3px 0;
  }

  a:hover {
    color: var(--ink);
  }

  a:focus-visible {
    outline-offset: -3px;
  }

  a[aria-current="page"] {
    color: var(--ink);
    font-weight: 600;
    border-bottom-color: var(--you);
  }

  search {
    display: flex;
    flex: none;
  }

  .search {
    gap: var(--space-8);
  }
</style>
