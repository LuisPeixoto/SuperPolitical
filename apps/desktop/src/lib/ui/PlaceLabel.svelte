<script lang="ts">
  /** The name of a place over the map. `rank` 1 is a country or a large city; 3 is a neighbourhood. */
  let { x, y, text, rank = 2 }: { x: number; y: number; text: string; rank?: 1 | 2 | 3 } = $props();
</script>

<span class="r{rank}" style:left="{x}px" style:top="{y}px">{text}</span>

<style>
  span {
    position: absolute;
    transform: translate(-50%, -50%);
    font-weight: 800;
    font-size: var(--size-caption);
    white-space: nowrap;
    pointer-events: none;
    paint-order: stroke;
    -webkit-text-stroke: 4px var(--outline);
  }

  .r1 {
    font-size: var(--size-lead);
  }

  .r3 {
    font-weight: 600;
    color: var(--body);
  }
</style>
