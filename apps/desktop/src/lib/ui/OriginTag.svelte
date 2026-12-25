<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";
  import Tag from "./Tag.svelte";
  import type { Tone } from "./types.ts";

  /** Where a number came from. Every value of the world keeps its origin, and the interface never hides it. */
  let { origin }: { origin: "official" | "estimated" | "generated" } = $props();
  const tones: Record<typeof origin, Tone> = { official: "muted", estimated: "warning", generated: "party-1" };
</script>

<Tag text={i18n.m.ui.origin[origin]} tone={tones[origin]} />
