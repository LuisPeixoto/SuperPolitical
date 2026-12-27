<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { LineInfo, SceneInfo } from "../../engine/story.ts";
  import { i18n } from "../../i18n/index.svelte.ts";
  import { asDate, format, game } from "../../stores/game.svelte.ts";
  import { faceOf, inWords, story } from "../../stores/story.svelte.ts";
  import Button from "../../ui/Button.svelte";
  import { music } from "../../music/index.svelte.ts";
  import { facePicture, type Mood } from "../../ui/face.ts";
  import { placePicture } from "../../ui/place.ts";
  import { sceneColors } from "../../tokens.ts";
  import { chances } from "../likely.svelte.ts";
  import { hush, speak } from "../voice.ts";
  import Brand from "./Brand.svelte";

  /** Somebody in front of you, in a place, with one sentence at a time. What can be answered appears when they are done. */
  let { scene, rank, tense, onend }: { scene: SceneInfo; rank: number; tense: boolean; onend: () => void } = $props();
  const m = $derived(i18n.m.play.day);

  interface Felt {
    who: string;
    mood: Mood;
  }
  // What is on the screen now. After an answer it is the reaction, and then what the engine says comes next.
  let shown = $state.raw(untrack(() => scene));
  let lines = $state.raw<LineInfo[]>(untrack(() => scene.lines));
  let at = $state(0);
  let answered = $state(false);
  let seen = $state.raw<Felt[]>(untrack(() => remember([], scene.lines[0])));
  let words = $state<HTMLElement>();

  const line = $derived(lines[at]);
  /** What was said just before stays in sight while an answer is chosen. */
  const before = $derived(lines[at - 1]);
  const last = $derived(at >= lines.length - 1);
  const asking = $derived(last && !answered);
  const cast = $derived(shown.cast);
  /** Who has just spoken stays in front while the narrator describes. */
  const front = $derived(seen.at(-1)?.who ?? cast[0]?.as);
  const speaker = $derived(cast.find((one) => one.as === front));
  const others = $derived(cast.filter((one) => one.as !== front).slice(0, 3));
  const moodOf = (who: string): Mood | null => seen.filter((one) => one.who === who).at(-1)?.mood ?? null;
  const picture = (one: (typeof cast)[number]) => facePicture(faceOf(one, moodOf(one.as), true), 900);
  const about = (one: (typeof cast)[number]) => inWords(one.title);
  const past = $derived(seen.filter((one) => one.who === front).slice(-4));

  /** Some things are not said face to face: a letter is read and a voice comes from far away. */
  const written = $derived(shown.set === "letter" ? shown.lines.filter((one) => quoted(one)) : []);
  const own = $derived(shown.scene.startsWith("write-"));
  const way = $derived(own || written.length ? "letter" : shown.set === "phone" ? "phone" : "face");

  // Every line can be heard, and what is said never goes on after the scene.
  $effect(() => {
    if (chances.voice && line) speak(inWords(line.text), line.who ? speaker?.person : undefined, line.mood);
    return hush;
  });

  // What matters most is heard without music.
  $effect(() => {
    if (scene.pull < 3) return;
    music.hush(true);
    return () => music.hush(false);
  });

  /** What somebody else wrote or said comes with its own marks. */
  const quoted = (line: LineInfo) => /^[“"]/.test(inWords(line.text));
  const marked = (line: LineInfo) => (line.who && !quoted(line) ? `“${inWords(line.text)}”` : inWords(line.text));

  function remember(before: Felt[], line?: LineInfo): Felt[] {
    return line?.who ? [...before, { who: line.who, mood: line.mood ?? "calm" }] : before;
  }

  async function next() {
    if (!last) {
      at += 1;
      seen = remember(seen, lines[at]);
    } else if (answered) {
      const now = story.now?.now;
      if (!now) return onend();
      [shown, lines, at, answered] = [now, now.lines, 0, false];
      seen = remember(seen, lines[0]);
    }
    await tick();
    words?.focus();
  }

  async function answer(choice: number) {
    if (!(await story.do({ tale: "answer", choice }))) return;
    const reply = story.now?.last?.reply ?? [];
    answered = true;
    if (!reply.length) {
      [lines, at] = [lines, lines.length - 1];
      return next();
    }
    [lines, at] = [reply, 0];
    seen = remember(seen, reply[0]);
    await tick();
    words?.focus();
  }

  /** Space, Enter and the numbers are enough for a whole scene. */
  function key(event: KeyboardEvent) {
    if (event.metaKey || event.ctrlKey || event.altKey || event.repeat) return;
    if (asking) {
      const choice = shown.choices[Number(event.key) - 1];
      if (choice && /^\d$/.test(event.key)) void answer(choice.at);
      return;
    }
    if (event.target instanceof HTMLElement && event.target.closest("button, a")) return;
    if (event.key === " " || event.key === "Enter" || event.key === "ArrowRight") {
      event.preventDefault();
      void next();
    }
  }
</script>

<svelte:window onkeydown={key} />

<main data-scene={shown.scene} data-asking={asking || undefined}>
  <img class="place" src={placePicture(shown.set, shown.slot, 1, rank, tense)} alt="" />
  {#if way === "letter"}
    <div class="paper" style:background={sceneColors.paper[0]}>
      {#if own}{#each shown.written as one, k (k)}<p class="t-panel-title">
            {inWords(one).replace(/^“|”$/g, "")}
          </p>{/each}{/if}
      {#each own ? [] : written as one, k (k)}<p class="t-panel-title">{inWords(one.text)}</p>{/each}
      {#if written[0]?.who}<span class="t-card-title sign">
          {cast.find((one) => one.as === written[0]?.who)?.person.name}
        </span>{/if}
    </div>
  {:else}
    <div class={["people", way, { several: others.length > 0 }]}>
      {#each others as one, k (one.as)}
        <img class="other" style:--k={k} src={picture(one)} alt={one.person.name} />
      {/each}
      {#if speaker}
        {#key speaker.as}<img class="front" src={picture(speaker)} alt={speaker.person.name} />{/key}
      {/if}
    </div>
  {/if}
  <div class="shade"></div>

  <Brand
    title={m.places[shown.set as keyof typeof m.places] ?? inWords(shown.title)}
    text={`${format().weekday(asDate(game.day ?? 0))}, ${m.slots[shown.slot]!.toLocaleLowerCase()}`}
  >
    <Button variant="quiet" href="#/world">{m.leave}</Button>
  </Brand>

  {#if past.length > 1 && speaker}
    <div class="faces" aria-hidden="true">
      {#each past as one, k (k)}
        <img class={{ now: k === past.length - 1 }} src={facePicture(faceOf(speaker, one.mood), 100)} alt="" />
      {/each}
    </div>
  {/if}

  <section class="words" aria-live="polite" tabindex="-1" bind:this={words}>
    {#if line}
      {#key `${at}${answered}${shown.scene}${shown.lines[0]?.text.pt}`}
        <div class="said">
          {#if asking && before}
            <p class="t-control-large before">{marked(before)}</p>
          {/if}
          {#if line.who && speaker}
            <span class="t-card-title who">
              {speaker.person.name}<small class="t-control-large">
                {about(speaker) || (line.mood ? m.moods[line.mood] : "")}
              </small>
            </span>
            <p class="t-display-small quote">{marked(line)}</p>
          {:else}
            <p class="told">{inWords(line.text)}</p>
          {/if}
        </div>
      {/key}
    {/if}
  </section>

  <div class="answers">
    {#if asking}
      {#each shown.choices as choice (choice.at)}
        <button type="button" disabled={story.busy} onclick={() => answer(choice.at)}>
          <span class="t-card-title">{inWords(choice.text)}</span>
          {#if choice.hint}<small class="t-control-large">{inWords(choice.hint)}</small>{/if}
        </button>
      {/each}
    {:else}
      <div class="go"><Button size="large" onclick={next}>{m.next}</Button></div>
    {/if}
  </div>
</main>

<style>
  main {
    position: relative;
    height: 100%;
    overflow: hidden;
    background: var(--bg);
    display: grid;
    grid-template: auto minmax(0, 1fr) auto / 1fr minmax(560px, 47%);
  }

  .place,
  .shade {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 100%;
  }

  .shade {
    background:
      linear-gradient(90deg, transparent 34%, var(--overlay) 58%, var(--bg) 100%),
      linear-gradient(0deg, var(--bg) 0, transparent 30%);
  }

  .people {
    position: absolute;
    inset: 0;
  }

  .people img {
    position: absolute;
    bottom: 0;
    transition: opacity var(--motion-slow) var(--easing);
  }

  .front {
    left: 5%;
    height: 86%;
    animation: step var(--motion-slow) var(--easing);
  }

  .several .front {
    left: 11%;
    height: 80%;
  }

  .other {
    height: 58%;
    left: calc(-3% + var(--k) * 33%);
    filter: brightness(0.62) saturate(0.8);
  }

  .other:nth-of-type(3) {
    left: 22%;
    height: 48%;
  }

  /* A voice has a face only in the head of who hears it. */
  .phone .front {
    left: 12%;
    bottom: 22%;
    height: 56%;
    border: 2px solid var(--line-strong);
    border-radius: var(--radius-pill);
    background: var(--panel);
    filter: brightness(0.78) saturate(0.7);
    aspect-ratio: 1;
    object-fit: cover;
    object-position: 50% 20%;
  }

  .paper {
    position: absolute;
    left: 14%;
    top: 21%;
    width: 29%;
    display: flex;
    flex-direction: column;
    gap: var(--space-20);
    padding: var(--space-26);
    color: var(--bg);
    rotate: -5deg;
  }

  .paper p {
    margin: 0;
    font-style: italic;
    font-weight: 400;
    line-height: 1.4;
  }

  .sign {
    font-style: italic;
  }

  main > :global(header) {
    grid-column: 1 / -1;
  }

  .words {
    grid-column: 2;
    position: relative;
    padding: 7vh var(--space-40) var(--space-20) 0;
    outline: none;
    overflow-y: auto;
  }

  .said {
    animation: step var(--motion-slow) var(--easing);
  }

  .before {
    margin: 0 0 var(--space-20);
    color: var(--muted);
    font-weight: 400;
    line-height: 1.4;
  }

  .who {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    font-weight: 600;
  }

  .who small {
    color: var(--muted);
    font-weight: 400;
  }

  .quote,
  .told {
    margin: var(--space-18) 0 0;
    font-size: clamp(var(--size-title-side), 2.35vw, var(--size-display-small));
    font-weight: 800;
    line-height: 1.16;
    text-wrap: pretty;
  }

  .told {
    font-size: clamp(var(--size-panel-title), 1.75vw, var(--size-title));
    font-weight: 400;
    line-height: 1.32;
    color: var(--body);
  }

  .answers {
    grid-column: 2;
    position: relative;
    padding: 0 var(--space-40) 6vh 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  .answers > button {
    min-height: 66px;
    padding: var(--space-12) var(--space-20);
    display: flex;
    align-items: center;
    gap: var(--space-20);
    text-align: left;
    color: var(--ink);
    background: var(--overlay);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-figure);
    transition:
      border-color var(--motion-fast) var(--easing),
      background var(--motion-fast) var(--easing);
  }

  .answers > button:hover,
  .answers > button:focus-visible {
    border-color: var(--ink);
    background: var(--raised);
  }

  .answers > button span {
    flex: 1;
    font-weight: 600;
    line-height: 1.3;
  }

  .answers small {
    max-width: 38%;
    text-align: right;
    color: var(--body);
    font-weight: 400;
  }

  .faces {
    position: absolute;
    left: var(--space-40);
    bottom: 6vh;
    display: flex;
    gap: var(--space-10);
  }

  .faces img {
    width: 66px;
    height: 78px;
    object-fit: cover;
    object-position: 50% 30%;
    border: 2px solid var(--line);
    border-radius: var(--radius-field);
  }

  .faces .now {
    border-color: var(--you);
  }

  @keyframes step {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
