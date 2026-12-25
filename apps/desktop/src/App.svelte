<script lang="ts">
  import symbol from "$design/symbol.svg";
  import { i18n } from "$lib/i18n/index.svelte.ts";
</script>

<main>
  <img src={symbol} alt="" width="130" height="130" />
  <h1 class="t-display">{i18n.m.app.name}</h1>
  <p class="t-lead body">{i18n.m.soon.text}</p>
</main>

<style>
  main {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-20);
  }
</style>
