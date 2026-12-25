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
  /** Ten letters wide in the text of the names, which grows with the size of the text the player chose. */
  let ten = $state(145);
  const scale = $derived(ten / 145);
  const placed = $derived(
    treemap(
      tiles.map((tile) => tile.value),
      width,
      height,
    ),
  );
</script>

<div class="t-row probe" bind:clientWidth={ten} aria-hidden="true"></div>
<ul bind:clientWidth={width} style:height="{height}px" aria-label={label}>
  {#each placed as box (box.index)}
    {const tile = $derived(tiles[box.index]!)}
    {const room = $derived((box.width - 26) / scale)}
    <li
      title="{tile.name}, {tile.text}"
      style:left="{box.x}px"
      style:top="{box.y}px"
      style:width="{box.width - 3}px"
      style:height="{box.height - 3}px"
      style:background="var(--{tile.color})"
    >
      <strong class={["t-row", { "hidden-text": room < tile.name.length * 9.4 || box.height < 34 * scale }]}>
        {tile.name}
      </strong>
      <span class={["t-detail", { "hidden-text": room < tile.text.length * 7.6 || box.height < 62 * scale }]}>
        {tile.text}
      </span>
    </li>
  {/each}
</ul>

<style>
  .probe {
    position: absolute;
    width: 10em;
    height: 0;
    visibility: hidden;
  }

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
