<script lang="ts">
  import type { StoryInfo } from "../../engine/story.ts";
  import { fill, i18n } from "../../i18n/index.svelte.ts";
  import { asDate, format, game } from "../../stores/game.svelte.ts";
  import { faceOf, inWords } from "../../stores/story.svelte.ts";
  import Button from "../../ui/Button.svelte";
  import { facePicture } from "../../ui/face.ts";
  import Icon from "../../ui/Icon.svelte";
  import { placePicture } from "../../ui/place.ts";
  import { date } from "../text.ts";
  import Brand from "./Brand.svelte";

  /** What stays of the day, and what only tomorrow answers. */
  let { now, desk, onnext }: { now: StoryInfo; desk: string; onnext: () => void } = $props();
  const m = $derived(i18n.m.play.day);
  const hook = $derived(now.tomorrow);
  const who = $derived(hook?.cast[0]);
  const stayed = $derived([
    ...now.lived.map((one) => ({
      icon: "character",
      good: true,
      text: `${inWords(one.title)}. ${inWords(one.said)}`,
    })),
    ...now.told.map((one) => ({ icon: "alert", good: false, text: inWords(one.text) })),
  ]);
  const promise = $derived([...now.promises].sort((a, b) => a.due - b.due)[0]);

  /** There is always something that today did not answer: who is coming, a word that was given, or only silence. */
  const title = $derived(
    hook
      ? inWords(hook.text)
      : promise
        ? fill(format().plural(m.owed, promise.due - now.day), { name: promise.to.name.split(" ")[0]! })
        : stayed.length
          ? m.over
          : m.quiet,
  );

  async function stop() {
    if (!game.shared) await game.act("save", {});
    location.hash = "/";
  }
</script>

<main>
  <img class="place" src={placePicture(hook?.set ?? "home", 2)} alt="" />
  {#if who}<img class="who" src={facePicture(faceOf(who, "false", true), 900)} alt={who.person.name} />{/if}
  <div class="shade"></div>
  <Brand title={m.end} text={`${format().weekday(asDate(now.day))}, ${format().date(asDate(now.day))}`}>
    <Button href={desk}>{m.work}</Button>
  </Brand>
  <section>
    <h1 class="t-display">{title}</h1>
    {#if !hook && !stayed.length}<p class="t-panel-title quiet">{m.quietText}</p>{/if}
    {#if stayed.length || promise}
      <ul>
        {#each stayed.slice(0, 3) as one (one.text)}
          <li>
            <span class={["mark", { good: one.good }]}><Icon name={one.icon} size={20} /></span>
            <p class="t-card-title">{one.text}</p>
          </li>
        {/each}
        {#if promise}
          <li>
            <span class="mark"><Icon name="laws" size={20} /></span>
            <p class="t-card-title">
              {fill(m.promise, {
                name: promise.to.name,
                text: inWords(promise.text).toLocaleLowerCase(),
                day: date(promise.due),
              })}
            </p>
          </li>
        {/if}
      </ul>
    {/if}
    <footer>
      {#if !game.shared}
        <Button variant="primary" size="hero" busy={game.pulse.advancing} onclick={onnext}>
          {hook ? m.tomorrow : m.calm}
        </Button>
      {/if}
      <Button size="hero" onclick={stop}>{m.stop}</Button>
      <span class="t-control-large">{m.kept}</span>
    </footer>
  </section>
</main>

<style>
  main {
    position: relative;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    background: var(--bg);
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
    background: linear-gradient(90deg, var(--bg) 30%, var(--overlay) 52%, transparent 86%);
  }

  .who {
    position: absolute;
    right: 3%;
    bottom: 0;
    height: 84%;
    filter: brightness(0.72);
  }

  section {
    position: relative;
    flex: 1;
    min-height: 0;
    width: min(860px, 58%);
    padding: 8vh 0 7vh 5%;
    display: flex;
    flex-direction: column;
    gap: 4vh;
  }

  h1 {
    margin: 0;
    font-size: clamp(var(--size-title), 3.4vw, var(--size-display));
    font-weight: 800;
    line-height: 1.06;
    text-wrap: balance;
  }

  .quiet {
    margin: 0;
    color: var(--body);
    font-weight: 400;
  }

  ul {
    margin: auto 0 0;
    padding: 0;
    list-style: none;
    overflow-y: auto;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-18);
    padding: var(--space-14) 0;
    border-top: 1px solid var(--line);
  }

  li p {
    margin: 0;
    font-weight: 400;
    line-height: 1.35;
  }

  .mark {
    flex: none;
    width: 42px;
    height: 42px;
    display: grid;
    place-items: center;
    border: 2px solid var(--warning);
    border-radius: var(--radius-pill);
    color: var(--warning);
  }

  .good {
    border-color: var(--positive);
    color: var(--positive);
  }

  footer {
    margin-top: auto;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-14);
    color: var(--muted);
  }

  ul + footer {
    margin-top: 0;
  }
</style>
