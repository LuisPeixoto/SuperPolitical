<script lang="ts">
  import { treemap } from "./geometry.ts";

  /** Each area is a value and each colour a step of a scale. The text only appears where it fits, and always in the title. */
  let {
    label,
    tiles,
    height = 300,
  }: {
    label: string;
    tiles: readonly { name: string; value: number; text: string; color: string }[];
    height?: number;
  } = $props();
  let width = $state(600);
  const placed = $derived(
    treemap(
      tiles.map((tile) => tile.value),
      width,
      height,
    ),
  );
</script>

<ul bind:clientWidth={width} style:height="{height}px" aria-label={label}>
  {#each placed as box (box.index)}
    {const tile = $derived(tiles[box.index]!)}
    <li
      title="{tile.name}, {tile.text}"
      style:left="{box.x}px"
      style:top="{box.y}px"
      style:width="{box.width - 3}px"
      style:height="{box.height - 3}px"
      style:background="var(--{tile.color})"
    >
      <strong class={["t-row", { "hidden-text": box.width < 26 + tile.name.length * 8.6 || box.height < 34 }]}>
        {tile.name}
      </strong>
      <span class={["t-detail", { "hidden-text": box.width < 26 + tile.text.length * 7.6 || box.height < 62 }]}>
        {tile.text}
      </span>
    </li>
  {/each}
</ul>

<style>
  ul {
    position: relative;
    width: 100%;
    min-width: 0;
  }

  li {
    position: absolute;
    border-radius: var(--radius-tile);
    color: var(--bg);
    padding: var(--space-8) var(--space-10);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    overflow: hidden;
  }

  strong {
    font-weight: 800;
  }

  strong,
  span {
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
