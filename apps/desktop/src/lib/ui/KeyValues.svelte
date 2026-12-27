<script lang="ts">
  import Gloss from "./Gloss.svelte";
  import { tone, type Tone } from "./types.ts";

  export interface KeyValue {
    label: string;
    value: string;
    tone?: Tone;
  }
  let { rows, height = 38 }: { rows: readonly KeyValue[]; height?: number } = $props();
</script>

<dl>
  {#each rows as row (row.label)}
    <div style:min-height="{height}px">
      <dt class="t-base muted"><Gloss text={row.label} /></dt>
      <dd class="t-base numbers" style:color={row.tone && tone(row.tone)}>{row.value}</dd>
    </div>
  {/each}
</dl>

<style>
  dl {
    flex: 1 1 auto;
    display: flex;
    flex-direction: column;
  }

  div {
    flex: 1 1 auto;
    max-height: 62px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-12);
    border-top: 1px solid var(--line);
  }

  dd {
    font-weight: 600;
    text-align: right;
  }
</style>
