<script lang="ts">
  import { tone, type Tone } from "./types.ts";

  let { items }: { items: readonly { label: string; tone: Tone; note?: string }[] } = $props();
</script>

<ul>
  {#each items as item (item.label)}
    <li class="t-caption">
      <span class="dot" style:background={tone(item.tone)}></span>{item.label}{#if item.note}<span class="muted">
          {item.note}
        </span>{/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-6) var(--space-16);
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-6);
  }

  .dot {
    width: 11px;
    height: 11px;
    border-radius: var(--radius-pill);
    flex: none;
  }
</style>
