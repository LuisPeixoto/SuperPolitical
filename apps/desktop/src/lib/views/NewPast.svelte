<script lang="ts">
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { draft } from "../stores/draft.svelte.ts";
  import Button from "../ui/Button.svelte";
  import { faceKey, facePicture, type Mood } from "../ui/face.ts";
  import { profession } from "../world/text.ts";
  import Brand from "../world/day/Brand.svelte";

  /** Five questions about before. Each answer changes a little who the player is, and says so only with words. */
  const m = $derived(i18n.m.play.lives);
  /** What each answer moves: the nature (ambition, honesty, empathy, caution, charisma, loyalty) and the skills (speaking, dealing, managing, knowing, lasting, organizing). */
  type Move = [nature: Partial<Record<number, number>>, skill: number];
  const moves: Move[][] = [
    [
      [{ 1: 16 }, 4],
      [{ 1: -16, 4: 8 }, 1],
      [{ 3: 12 }, 2],
      [{ 0: 8, 4: 12 }, 0],
    ],
    [
      [{ 2: 14, 5: 6 }, 1],
      [{ 3: 12, 1: 4 }, 3],
      [{ 0: 12, 5: -6 }, 4],
      [{ 2: 8, 0: 8 }, 5],
    ],
    [
      [{ 0: 10, 1: 10 }, 0],
      [{ 2: 14 }, 1],
      [{ 3: 14 }, 3],
      [{ 1: -10, 4: 8 }, 1],
    ],
    [
      [{ 5: 16, 2: 6 }, 4],
      [{ 3: 16 }, 2],
      [{ 4: 16 }, 5],
      [{ 3: 6, 1: 6 }, 3],
    ],
    [
      [{ 2: 10, 4: 8 }, 0],
      [{ 3: 14 }, 4],
      [{ 0: 14, 2: -8 }, 5],
      [{ 2: 16 }, 1],
    ],
  ];
  const moods: Mood[] = ["curious", "hurt", "angry", "smile", "cold"];
  let at = $state(0);
  let answers = $state<number[]>([]);
  const question = $derived(m.questions[at]!);
  $effect(() => {
    if (draft.town === null || !draft.traits) location.hash = "/new";
  });
  const picture = $derived(
    draft.traits
      ? facePicture(
          faceKey({
            looks: draft.traits.looks,
            female: draft.female,
            age: [8, 12, 15, 19, draft.age][at]!,
            seed: 0,
            mood: moods[at],
            bare: true,
            plain: true,
          }),
          900,
        )
      : undefined,
  );

  function next(): void {
    if (at < m.questions.length - 1) return void (at += 1);
    if (draft.traits) {
      const { nature, skills } = draft.traits;
      const between = (value: number) => Math.max(0, Math.min(100, Math.round(value)));
      answers.forEach((answer, k) => {
        const [moved, skill] = moves[k]![answer]!;
        for (const [name, by] of Object.entries(moved)) nature[Number(name)] = between(nature[Number(name)]! + by!);
        skills[skill] = between(skills[skill]! + 4);
      });
    }
    location.hash = "/creating";
  }
</script>

<main>
  <img class="who" src={picture} alt="" />
  <div class="shade"></div>
  <Brand
    title={`${draft.given} ${draft.family}`}
    text={draft.traits ? profession({ female: draft.female }, draft.traits) : ""}
  />
  <section>
    <span class="t-panel-title step">{fill(m.step, { now: at + 1, all: m.questions.length })}</span>
    <h1 class="t-display-small">{question.ask}</h1>
    <div class="answers" role="radiogroup" aria-label={question.ask}>
      {#each question.answers as [text, note], k (k)}
        <button type="button" role="radio" aria-checked={answers[at] === k} onclick={() => (answers[at] = k)}>
          <span class="t-card-title">{text}</span><small class="t-control-large">{note}</small>
        </button>
      {/each}
    </div>
    <footer>
      <span class="t-control-large">{m.quiet}</span>
      <Button size="hero" href="#/new/character">{m.look}</Button>
      <Button size="hero" variant="primary" disabled={answers[at] === undefined} onclick={next}>
        {at < m.questions.length - 1 ? m.next : m.begin}
      </Button>
    </footer>
  </section>
</main>

<style>
  main {
    position: relative;
    height: 100%;
    overflow: hidden auto;
    display: flex;
    flex-direction: column;
    background: var(--bg);
  }

  .who {
    position: absolute;
    left: 4%;
    bottom: 0;
    height: 88%;
  }

  .shade {
    position: absolute;
    inset: 0;
    background: linear-gradient(0deg, var(--bg) 0, transparent 26%);
  }

  section {
    position: relative;
    flex: 1;
    width: 48%;
    margin-left: auto;
    padding: 8vh 5% 6vh 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-26);
  }

  .step {
    color: var(--muted);
    font-weight: 400;
  }

  h1 {
    margin: 0;
    font-size: clamp(var(--size-title-side), 2.6vw, var(--size-display));
    text-wrap: balance;
  }

  .answers {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  .answers button {
    min-height: 66px;
    padding: var(--space-12) var(--space-20);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-20);
    text-align: left;
    color: var(--ink);
    background: var(--overlay);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-figure);
  }

  .answers button:hover {
    border-color: var(--ink);
  }

  .answers [aria-checked="true"] {
    border-color: var(--you);
    background: var(--raised);
  }

  .answers span {
    font-weight: 600;
  }

  small {
    color: var(--body);
    font-weight: 400;
    text-align: right;
  }

  footer {
    margin-top: auto;
    display: flex;
    align-items: center;
    gap: var(--space-12);
  }

  footer span {
    flex: 1;
    color: var(--muted);
    font-weight: 400;
  }
</style>
