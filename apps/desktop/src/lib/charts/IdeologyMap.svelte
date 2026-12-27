<script lang="ts">
  import { tone, type Tone } from "../ui/types.ts";

  /** Parties by what they defend. The two axes go from −100 to 100, and the size is the number of seats. */
  interface Props {
    label: string;
    parties: readonly { short: string; name: string; economy: number; customs: number; seats: number; tone: Tone }[];
    you?: { economy: number; customs: number; name: string };
    ends: { left: string; right: string; top: string; bottom: string };
  }
  let { label, parties, you, ends }: Props = $props();
  let width = $state(560);
  const height = 330;
  const most = $derived(Math.max(1, ...parties.map((party) => party.seats)));
  const x = (value: number) => width / 2 + (value / 100) * (width / 2 - 44);
  const y = (value: number) => height / 2 - (value / 100) * (height / 2 - 34);
</script>

<div bind:clientWidth={width}>
  <svg
    {width}
    {height}
    viewBox="0 0 {width} {height}"
    role="img"
    aria-label="{label}: {parties.map((party) => `${party.name}, ${party.seats}`).join('; ')}"
  >
    <path d="M{width / 2} 0V{height}M0 {height / 2}H{width}" stroke="var(--line)" stroke-width="2" />
    <text x="0" y={height / 2 - 8}>{ends.left}</text>
    <text x={width} y={height / 2 + 20} text-anchor="end">{ends.right}</text>
    <text x={width / 2 + 10} y="13">{ends.top}</text>
    <text x={width / 2 + 10} y={height - 4}>{ends.bottom}</text>
    {#each parties as party (party.short)}
      {const radius = $derived(14 + 22 * Math.sqrt(party.seats / most))}
      <circle
        cx={x(party.economy)}
        cy={y(party.customs)}
        r={radius}
        fill={tone(party.tone)}
        stroke="var(--panel)"
        stroke-width="2"
      />
      <text class="party" x={x(party.economy)} y={y(party.customs) + 5}>{party.short}</text>
    {/each}
    {#if you}
      <circle cx={x(you.economy)} cy={y(you.customs)} r="8" fill="var(--you)" stroke="var(--panel)" stroke-width="2" />
      <text class="you" x={x(you.economy)} y={y(you.customs) + 25}>{you.name}</text>
    {/if}
  </svg>
</div>

<style>
  div {
    min-width: 0;
    width: 100%;
  }

  svg {
    display: block;
    max-width: 100%;
  }

  text {
    fill: var(--muted);
    font-size: var(--size-caption);
  }

  .party {
    fill: var(--bg);
    font-weight: 800;
    font-size: var(--size-lead);
    text-anchor: middle;
  }

  .you {
    stroke: var(--panel);
    stroke-width: 4;
    paint-order: stroke;
    fill: var(--ink);
    font-weight: 600;
    text-anchor: middle;
  }
</style>
