<script lang="ts">
  import { tone, type Part } from "../ui/types.ts";
  import { hemicycle, path } from "./geometry.ts";

  /** A chamber, seat by seat. The parts are read from the left wing to the right wing, and the player's seat is always orange. */
  interface Props {
    label: string;
    parts: readonly Part[];
    rows?: number;
    seat?: number;
    inner?: number;
    outer?: number;
    title?: string;
    sub?: string;
    /** The number in the middle of a whole screen is larger than the one in a card. */
    big?: boolean;
  }
  let { label, parts, rows = 11, seat = 5, inner = 92, outer = 254, title, sub, big = false }: Props = $props();
  const total = $derived(parts.reduce((sum, part) => sum + part.value, 0));
  const seats = $derived(hemicycle(total, rows, inner, outer));
  const [width, height] = $derived([2 * (outer + seat + 2), outer + 2 * seat + 4]);
  const groups = $derived.by(() => {
    let from = 0;
    return parts.map((part) => seats.slice(from, (from += part.value)));
  });
</script>

<div role="img" aria-label="{label}: {parts.map((part) => part.label ?? part.value).join(', ')}">
  <svg
    viewBox="{-width / 2} {-(outer + seat + 2)} {width} {height}"
    style:max-width="{width}px"
    fill="none"
    stroke-width={seat * 2}
    stroke-linecap="round"
  >
    {#each groups as group, i (i)}<path
        d={group.map((s) => `${path([s])}h0`).join("")}
        stroke={tone(parts[i]!.tone)}
        style:animation-delay="{i * 60}ms"
      />{/each}
  </svg>
  {#if title}<span class="middle">
      <strong class={big ? "t-display-large" : "t-display-small"}>{title}</strong>{#if sub}<span
          class={["muted", big ? "t-control-large plain" : "t-base"]}
        >
          {sub}
        </span>{/if}
    </span>{/if}
</div>

<style>
  div {
    position: relative;
    display: flex;
    justify-content: center;
    min-width: 0;
  }

  /* A chamber fills from one wing to the other. */
  path {
    animation: sit var(--motion-slow) var(--easing) backwards;
  }

  @keyframes sit {
    from {
      opacity: 0;
    }
  }

  svg {
    display: block;
    width: 100%;
  }

  .middle {
    position: absolute;
    bottom: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .plain {
    font-weight: 400;
  }
</style>
