<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";

  /** The shape of what is coming, so the screen does not jump when it arrives. Shown only after a moment, because most answers are faster. */
  let { lines = 3, height, now = false }: { lines?: number; height?: number; now?: boolean } = $props();
</script>

<div class={{ now }} role="status" data-waiting={now ? undefined : ""} aria-label={i18n.m.ui.loading}>
  {#if height}<span class="block" style:height="{height}px"></span>{/if}
  {#each { length: lines } as _, i}<span class="line" style:width="{[100, 82, 64][i % 3]}%"></span>{/each}
</div>

<style>
  div {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    animation: appear var(--motion-slow) var(--easing) var(--motion-slow) backwards;
  }

  .now {
    animation: none;
  }

  span {
    display: block;
    background: var(--raised);
    border-radius: var(--radius-pill);
    animation: breathe var(--motion-loop) ease-in-out infinite alternate;
  }

  .line {
    height: 14px;
  }

  .block {
    border-radius: var(--radius-field);
  }

  @keyframes breathe {
    to {
      opacity: 0.45;
    }
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }
</style>
