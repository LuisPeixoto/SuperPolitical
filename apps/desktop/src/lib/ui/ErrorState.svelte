<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";

  /** What failed, in words, with a way out. */
  let { title, text, onretry }: { title: string; text: string; onretry?: () => void } = $props();
</script>

<div class="state" role="alert">
  <span class="mark"><Icon name="alert" size={24} /></span>
  <span class="words"><strong class="t-row">{title}</strong><span class="t-detail body">{text}</span></span>
  {#if onretry}<Button size="small" onclick={onretry}>{i18n.m.ui.retry}</Button>{/if}
</div>

<style>
  .state {
    display: flex;
    align-items: center;
    gap: var(--space-14);
    border: 1px solid var(--critical);
    border-radius: var(--radius-nav);
    padding: var(--space-12) var(--space-14);
  }

  .mark {
    color: var(--critical);
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
</style>
