<script lang="ts" module>
  import { i18n } from "../i18n/index.svelte.ts";

  let known: { terms: readonly (readonly [string, string])[]; find: RegExp } | undefined;
  /** The first word of a text that has an explanation, and what is around it. */
  export function glossed(text: string): { before: string; word: string; after: string; means: string } | null {
    const terms = i18n.m.gloss as readonly (readonly [string, string])[];
    if (known?.terms !== terms) {
      const words = [...terms].map(([word]) => word).sort((a, b) => b.length - a.length);
      known = { terms, find: new RegExp(`(?<![\\p{L}])(${words.join("|")})(?![\\p{L}])`, "iu") };
    }
    const found = known.find.exec(text);
    const means = found && terms.find(([word]) => word.toLowerCase() === found[0].toLowerCase())?.[1];
    if (!found || !means) return null;
    const end = found.index + found[0].length;
    return { before: text.slice(0, found.index), word: found[0], after: text.slice(end), means };
  }
</script>

<script lang="ts">
  import Tooltip from "./Tooltip.svelte";

  /** A label that explains its own hard word, in one sentence, under the pointer or in focus. */
  let { text }: { text: string } = $props();
  const parts = $derived(glossed(text));
</script>

{#if parts}{parts.before}<Tooltip lazy text={parts.means}>
    {#snippet children(id)}<button type="button" aria-describedby={id}>{parts.word}</button>{/snippet}
  </Tooltip>{parts.after}{:else}{text}{/if}

<style>
  button {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    letter-spacing: inherit;
    cursor: help;
    text-decoration: underline dotted var(--line-strong);
    text-underline-offset: 3px;
  }
</style>
