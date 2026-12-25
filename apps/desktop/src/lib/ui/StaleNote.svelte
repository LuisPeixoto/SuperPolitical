<script lang="ts">
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Icon from "./Icon.svelte";

  /** The information is old: the last date it was known. A government does not know everything at once. */
  let { date }: { date: string } = $props();
</script>

<span class="t-caption"><Icon name="alert" size={15} />{fill(i18n.m.ui.stale, { date })}</span>

<style>
  span {
    display: inline-flex;
    align-items: center;
    gap: var(--space-6);
    color: var(--warning);
  }
</style>
