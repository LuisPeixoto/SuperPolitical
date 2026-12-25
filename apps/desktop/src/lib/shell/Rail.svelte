<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";
  import Icon from "../ui/Icon.svelte";
  import type { Area } from "./types.ts";

  /** The areas of the game. An area that does not exist yet is not in the list. */
  let { areas, area }: { areas: readonly Area[]; area: string } = $props();
</script>

<nav aria-label={i18n.m.shell.main}>
  {#each areas as one (one.id)}
    <a href={one.href} class="t-rail" aria-current={one.id === area ? "page" : undefined}>
      <Icon name={one.icon} size={24} current={one.id === area} />
      <span title={one.label}>{one.label}</span>
    </a>
  {/each}
</nav>

<style>
  nav {
    width: var(--rail);
    flex: none;
    padding: var(--space-14) var(--space-6);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--space-2);
    border-right: 1px solid var(--line);
    background: var(--panel);
    overflow-y: auto;
  }

  /* With only a few areas they stay together at the top. */
  nav:not(:has(a:nth-child(7))) {
    justify-content: flex-start;
  }

  a {
    width: 80px;
    height: 69px;
    flex: 0 1 auto;
    min-height: 44px;
    border-radius: var(--radius-nav);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-6);
    text-decoration: none;
  }

  a:hover {
    background: color-mix(in srgb, var(--raised) 55%, transparent);
  }

  a[aria-current="page"] {
    background: var(--raised);
    font-weight: 600;
  }

  span {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-height: 940px) {
    a {
      gap: var(--space-2);
    }
  }
</style>
