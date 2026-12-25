<script lang="ts">
  import { tone, type Tone } from "../ui/types.ts";

  /** Technologies in columns, each one tied to what it needs. */
  let {
    label,
    nodes,
  }: {
    label: string;
    nodes: readonly {
      id: string;
      column: number;
      row: number;
      title: string;
      text: string;
      tone?: Tone;
      done?: boolean;
      needs?: readonly string[];
    }[];
  } = $props();
  let width = $state(900);
  const [box, tall] = [210, 60];
  const columns = $derived(1 + Math.max(...nodes.map((node) => node.column)));
  const rows = $derived(1 + Math.max(...nodes.map((node) => node.row)));
  const height = $derived(rows * 88);
  const left = (column: number) => (columns > 1 ? (column * (width - box)) / (columns - 1) : 0);
  const top = (row: number) => row * 88 + 14;
  const at = $derived(new Map(nodes.map((node) => [node.id, node])));
</script>

<div bind:clientWidth={width} style:height="{height}px" role="group" aria-label={label}>
  <svg {width} {height} viewBox="0 0 {width} {height}" aria-hidden="true">
    {#each nodes as node (node.id)}
      {#each node.needs ?? [] as need (need)}
        {const from = $derived(at.get(need))}
        {#if from}
          {const x1 = $derived(left(from.column) + box)}
          {const y1 = $derived(top(from.row) + tall / 2)}
          {const x2 = $derived(left(node.column))}
          {const y2 = $derived(top(node.row) + tall / 2)}
          <path
            d="M{x1} {y1}C{(x1 + x2) / 2} {y1} {(x1 + x2) / 2} {y2} {x2} {y2}"
            fill="none"
            stroke="var(--line-strong)"
            stroke-width="1.500"
          />
        {/if}
      {/each}
    {/each}
  </svg>
  {#each nodes as node (node.id)}
    <div
      class={["node", { done: node.done }]}
      style:left="{left(node.column)}px"
      style:top="{top(node.row)}px"
      style:width="{box}px"
      style:border-color={tone(node.tone, "off")}
    >
      <strong class="t-row">{node.title}</strong><span class="t-caption" style:color={tone(node.tone, "muted")}>
        {node.text}
      </span>
    </div>
  {/each}
</div>

<style>
  [role="group"] {
    position: relative;
    min-width: 660px;
    width: 100%;
  }

  svg {
    position: absolute;
    inset: 0;
  }

  .node {
    position: absolute;
    min-height: 60px;
    background: var(--panel);
    border: 2px solid var(--off);
    border-radius: var(--radius-tile);
    padding: var(--space-8) var(--space-12);
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: var(--space-2);
  }

  .done {
    background: var(--raised);
  }
</style>
