<script lang="ts">
  import Portrait from "../ui/Portrait.svelte";
  import { tone, type Tone } from "../ui/types.ts";

  /** The people around a person. A dashed line is a conflict, so the kind of link does not depend on colour alone. */
  interface Props {
    label: string;
    center: { person: string; name: string; role: string; tone: Tone };
    links: readonly { person: string; name: string; role: string; tone: Tone; conflict?: boolean }[];
    height?: number;
  }
  let { label, center, links, height = 520 }: Props = $props();
  let width = $state(790);
  const place = (i: number) => {
    const angle = (i * 2 * Math.PI) / links.length - Math.PI / 2;
    return {
      x: width / 2 + Math.cos(angle) * (width / 2 - 96),
      y: height / 2 - 14 + Math.sin(angle) * (height / 2 - 76),
    };
  };
</script>

<ul bind:clientWidth={width} style:height="{height}px" aria-label={label}>
  <svg {width} {height} viewBox="0 0 {width} {height}" aria-hidden="true">
    {#each links as link, i (link.person)}<path
        d="M{width / 2} {height / 2 - 14}L{place(i).x} {place(i).y}"
        stroke={tone(link.tone)}
        stroke-width="3"
        stroke-dasharray={link.conflict ? "7 6" : undefined}
      />{/each}
  </svg>
  {#each [{ ...center, x: width / 2, y: height / 2 - 14, size: 124 }, ...links.map( (link, i) => ({ ...link, ...place(i), size: 80 }) )] as one (one.person)}
    <li style:left="{one.x}px" style:top="{one.y - one.size / 2}px">
      <Portrait person={one.person} name={one.name} size={one.size} ring={one.tone} silent />
      <span class="words">
        <strong class="t-row">{one.name}</strong><span class="t-caption muted">{one.role}</span>
      </span>
    </li>
  {/each}
</ul>

<style>
  ul {
    position: relative;
    width: 100%;
    min-width: 560px;
  }

  svg {
    position: absolute;
    inset: 0;
  }

  li {
    position: absolute;
    width: 170px;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-4);
    text-align: center;
  }

  .words {
    display: flex;
    flex-direction: column;
    background: var(--bg);
    border-radius: var(--radius-tile);
    padding: var(--space-2) var(--space-8);
  }
</style>
