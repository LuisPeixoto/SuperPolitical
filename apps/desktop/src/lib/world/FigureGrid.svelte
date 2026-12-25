<script lang="ts">
  import type { FigureName, PlaceDetails } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Dialog from "../ui/Dialog.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { figure } from "./text.ts";

  /** Figures of a place in two columns. Each one says where it came from, and opens to tell the whole story (DAD-06). */
  let { details, names }: { details: PlaceDetails; names: readonly FigureName[] } = $props();
  const m = $derived(i18n.m.place);
  let open = $state<FigureName | null>(null);
  const origin = $derived(open && details.figures[open].origin);
  const colors: Record<"official" | "estimated" | "generated", Tone> = {
    official: "muted",
    estimated: "warning",
    generated: "party-1",
  };
</script>

<ul>
  {#each names as name (name)}
    {const one = $derived(details.figures[name])}
    <li>
      <button type="button" onclick={() => (open = name)} title={m.origin}>
        <span class="t-detail muted name">{m.figures[name]}</span>
        <strong class="t-row numbers">{figure(name, one.value)}</strong>
        <span class="t-caption origin" style:color={tone(colors[one.origin.confidence])}>
          <span aria-hidden="true">{m.short[one.origin.confidence]}</span>
          <span class="hidden-text">{i18n.m.ui.origin[one.origin.confidence]}</span>
        </span>
      </button>
    </li>
  {/each}
</ul>

<Dialog open={open !== null} title={open ? m.figures[open] : ""} onclose={() => (open = null)}>
  {#if open && origin}
    <strong class="t-figure numbers">{figure(open, details.figures[open].value)}</strong>
    <KeyValues
      rows={[
        { label: m.origin, value: i18n.m.ui.origin[origin.confidence], tone: colors[origin.confidence] },
        { label: m.period, value: origin.period },
      ]}
    />
    <p class="t-detail body selectable">{origin.source}</p>
    <p class="t-detail muted selectable" lang="en">{origin.how}</p>
  {/if}
</Dialog>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
    column-gap: var(--space-20);
  }

  li {
    border-top: 1px solid var(--line);
    min-width: 0;
  }

  button {
    width: 100%;
    min-height: 34px;
    border: 0;
    background: none;
    padding: var(--space-4) 0;
    display: flex;
    align-items: baseline;
    gap: var(--space-8);
    text-align: left;
  }

  button:hover {
    background: color-mix(in srgb, var(--raised) 45%, transparent);
  }

  .name {
    flex: 1;
    min-width: 0;
  }

  .origin {
    min-width: 26px;
    text-align: right;
  }

  p {
    overflow-wrap: anywhere;
  }
</style>
