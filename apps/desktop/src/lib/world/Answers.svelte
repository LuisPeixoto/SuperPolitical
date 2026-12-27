<script lang="ts">
  import type { Question } from "../engine/elections.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format } from "../stores/game.svelte.ts";
  import ChoiceCard from "../ui/ChoiceCard.svelte";
  import type { Tone } from "../ui/types.ts";
  import { meanOf, pleases, told } from "./votes.ts";

  /** The four ways to answer a question in public, with what each one tends to cause. Choosing one is saying it. */
  let {
    question,
    columns = 2,
    busy = false,
    onsay,
  }: { question: Question; columns?: 1 | 2; busy?: boolean; onsay: (choice: number) => void } = $props();
  const m = $derived(i18n.m.votes.debate);
  const f = $derived(format());
  const shade = (mean: number, risk: number): Tone =>
    risk > 35 ? "warning" : mean > 1 ? "positive" : mean < -1 ? "critical" : "muted";
</script>

<div style:--columns={columns}>
  {#each question.answers as answer, at (at)}
    {const mean = $derived(meanOf(answer.moods))}
    <ChoiceCard
      title={told(answer)}
      text={i18n.language === "pt-BR" ? answer.notePt : answer.noteEn}
      effect={[
        fill(m.gain, { value: f.signed(mean / 4) }),
        ...(answer.risk > 20 ? [fill(m.risk, { value: f.percent(answer.risk) })] : []),
        ...(pleases(answer.moods) && mean > 0 ? [pleases(answer.moods)] : []),
      ].join(", ")}
      tone={shade(mean, answer.risk)}
      disabled={busy}
      onclick={() => onsay(at)}
    />
  {/each}
</div>

<style>
  div {
    display: grid;
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
    gap: var(--space-12);
  }
</style>
