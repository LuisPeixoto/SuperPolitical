<script lang="ts">
  import type { ComponentProps, Snippet } from "svelte";
  import { i18n } from "../i18n/index.svelte.ts";
  import Header from "./Header.svelte";
  import Rail from "./Rail.svelte";
  import Subnav from "./Subnav.svelte";
  import type { Area, Section } from "./types.ts";

  /** The frame of every screen: who, how the country is, when, and where to go. */
  interface Props extends ComponentProps<typeof Header> {
    areas: readonly Area[];
    area: string;
    sections: readonly Section[];
    section: string;
    searchHref?: string;
    children: Snippet;
  }
  let { areas, area, sections, section, searchHref, children, ...header }: Props = $props();
  let content: HTMLElement;
</script>

<div class="shell">
  <button type="button" class="skip t-base" onclick={() => content.focus()}>{i18n.m.shell.skip}</button>
  <Header {...header} />
  <Subnav {sections} {section} {searchHref} />
  <div class="body">
    <Rail {areas} {area} />
    <main tabindex="-1" bind:this={content}>{@render children()}</main>
  </div>
</div>

<style>
  .shell {
    height: 100%;
    display: flex;
    flex-direction: column;
    position: relative;
  }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    color: inherit;
  }

  main {
    flex: 1;
    min-width: 0;
    display: flex;
    outline: 0;
  }

  .skip {
    position: absolute;
    z-index: 50;
    left: var(--space-20);
    top: var(--space-10);
    height: var(--control);
    border: 0;
    border-radius: var(--radius-pill);
    background: var(--ink);
    color: var(--bg);
    font-weight: 600;
    padding: 0 var(--space-16);
  }

  .skip:not(:focus) {
    clip-path: inset(50%);
    pointer-events: none;
  }
</style>
