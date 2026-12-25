<script lang="ts">
  import { tone, type Tone } from "../ui/types.ts";
  import { line, path, scale } from "./geometry.ts";

  interface Props {
    /** A sentence that says what the chart shows. */
    label: string;
    series: readonly { values: readonly number[]; tone: Tone }[];
    min: number;
    max: number;
    ticks: readonly number[];
    /** Marks of the horizontal axis, spread evenly from start to end. */
    labels: readonly string[];
    format?: (value: number) => string;
    height?: number;
    /** A range that is considered good, such as the target of inflation. */
    band?: readonly [number, number];
    /** What may come: it starts where the series ends, at `from` (0 to 1) of the width. */
    fan?: { from: number; high: readonly number[]; middle: readonly number[]; low: readonly number[] };
  }
  let { label, series, min, max, ticks, labels, format = String, height = 170, band, fan }: Props = $props();
  let width = $state(400);
  let gutter = $state(36);
  const [top, bottom] = [8, 26];
  const y = $derived(scale(min, max, height - bottom, top));
  const right = $derived(width - 8);
  const end = $derived(fan ? gutter + (right - gutter) * fan.from : right);
  const across = (count: number, from: number, to: number) => (i: number) =>
    from + ((to - from) * i) / Math.max(1, count - 1);
  const texts = $derived(ticks.map(format));
  $effect(() => {
    // The gutter fits the longest mark, whatever the language and the size of the text.
    void texts;
    void width;
    const marks = [...(svg?.querySelectorAll<SVGTextElement>(".tick") ?? [])];
    if (marks.length) gutter = Math.ceil(Math.max(...marks.map((mark) => mark.getComputedTextLength()))) + 10;
  });
  let svg: SVGSVGElement;
</script>

<div bind:clientWidth={width}>
  <svg bind:this={svg} {width} {height} viewBox="0 0 {width} {height}" role="img" aria-label={label}>
    {#if band}<rect
        x={gutter}
        y={y(band[1])}
        width={Math.max(0, right - gutter)}
        height={y(band[0]) - y(band[1])}
        fill="var(--positive)"
        opacity=".14"
      />{/if}
    {#each ticks as value, i (value)}
      <path d="M{gutter} {y(value)}H{right}" stroke="var(--line)" />
      <text class="tick" x={gutter - 8} y={y(value) + 4} text-anchor="end">{texts[i]}</text>
    {/each}
    {#each labels as text, i (i)}
      <text
        x={across(labels.length, gutter, right)(i)}
        y={height - 4}
        text-anchor={i === 0 ? "start" : i === labels.length - 1 ? "end" : "middle"}
      >
        {text}
      </text>
    {/each}
    {#if fan}
      {const x = $derived(across(fan.high.length, end, right))}
      <path
        d={path([...line(fan.high, x, y), ...line(fan.low, x, y).reverse()], true)}
        fill="var(--warning)"
        opacity=".18"
      />
      {#each [[fan.high, "critical"], [fan.middle, "warning"], [fan.low, "positive"]] as const as [values, name] (name)}
        <path
          d={path(line(values, x, y))}
          fill="none"
          stroke={tone(name)}
          stroke-width="2.500"
          stroke-dasharray="6 5"
        />
      {/each}
    {/if}
    {#each series as one, i (i)}
      <path
        d={path(line(one.values, across(one.values.length, gutter, end), y))}
        fill="none"
        stroke={tone(one.tone)}
        stroke-width="2.500"
        stroke-linejoin="round"
      />
    {/each}
    {#if series[0] && !fan}<circle
        cx={right}
        cy={y(series[0].values.at(-1)!)}
        r="4.500"
        fill={tone(series[0].tone)}
      />{/if}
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
</style>
