<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";

  let { text, from, mine = false }: { text: string; from: string; mine?: boolean } = $props();
</script>

<p class={["t-lead", { mine }]}><span class="hidden-text">{mine ? i18n.m.ui.you : from}: </span>{text}</p>

<style>
  p {
    align-self: flex-start;
    max-width: 78%;
    background: var(--raised);
    border-radius: var(--radius-card);
    padding: var(--space-12) var(--space-16);
    font-weight: 400;
    line-height: 1.45;
  }

  .mine {
    align-self: flex-end;
    background: var(--you);
    color: var(--bg);
  }
</style>
