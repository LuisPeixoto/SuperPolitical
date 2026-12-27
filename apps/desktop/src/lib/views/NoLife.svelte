<script lang="ts">
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import EmptyState from "../ui/EmptyState.svelte";

  /** What a screen about a life says in a world where nobody plays. */
  const m = $derived(i18n.m.play.day);
</script>

<Board><EmptyState title={m.nobody} text={m.nobodyText} icon="character" /></Board>
