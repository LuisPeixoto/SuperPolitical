<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import Tag from "./Tag.svelte";
  import { tone as color, type Tone } from "./types.ts";

  /** One line of a list: what it is, what it means and its state. */
  let {
    title,
    text,
    tag,
    tone = "muted",
    icon,
    children,
  }: { title: string; text?: string; tag?: string; tone?: Tone; icon?: string; children?: Snippet } = $props();
</script>

<div class="row">
  {#if icon}<span style:color={color(tone)}><Icon name={icon} size={22} /></span>{/if}
  <span class="words">
    <span class="t-row">{title}</span>
    {#if text}<span class="t-detail body">{text}</span>{/if}
  </span>
  {#if tag}<Tag text={tag} {tone} />{/if}
  {@render children?.()}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-12);
    min-width: 0;
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
</style>
