<script lang="ts">
  import Gloss from "./Gloss.svelte";
  import { i18n } from "../i18n/index.svelte.ts";
  import { tone, type Tone } from "./types.ts";

  /** A number that matters, its name and how it changed. The change says its direction in words too. */
  interface Props {
    label: string;
    value: string;
    change?: string;
    changeTone?: Tone;
    valueTone?: Tone;
    size?: "normal" | "small";
    /** Opens what the number is made of. */
    onopen?: () => void;
  }
  let { label, value, change, changeTone = "muted", valueTone, size = "normal", onopen }: Props = $props();
  const direction = $derived(change?.startsWith("+") ? i18n.m.ui.up : change?.startsWith("−") ? i18n.m.ui.down : "");
</script>

{#snippet inside()}
  <span class="t-caption muted">
    {#if onopen}{label}{:else}<Gloss text={label} />{/if}
  </span>
  <span class="line">
    <strong
      class={["numbers", size === "small" ? "t-card-title-small" : "t-figure"]}
      style:color={valueTone && tone(valueTone)}
    >
      {value}
    </strong>
    {#if change}<span class="t-caption numbers" style:color={tone(changeTone)}>
        {#if direction}<span class="hidden-text">{direction}</span>{/if}{change}
      </span>{/if}
  </span>
{/snippet}

{#if onopen}
  <button type="button" class="figure" onclick={onopen}>{@render inside()}</button>
{:else}
  <div class="figure">{@render inside()}</div>
{/if}

<style>
  .figure {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    text-align: left;
    min-width: 0;
  }

  .line {
    display: flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: 0 var(--space-6);
    white-space: nowrap;
  }

  button {
    border: 0;
    background: none;
    padding: 0;
    border-radius: var(--radius-tile);
  }

  button:hover strong {
    text-decoration: underline;
    text-decoration-thickness: 1px;
    text-underline-offset: 4px;
  }
</style>
