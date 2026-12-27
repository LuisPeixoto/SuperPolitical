<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { StoryAnswers, VoiceInfo } from "../engine/story.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { circle } from "../stores/circle.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { inWords } from "../stores/story.svelte.ts";
  import Button from "../ui/Button.svelte";
  import { faceKey, facePicture } from "../ui/face.ts";
  import { placePicture } from "../ui/place.ts";
  import Face from "../world/circle/Face.svelte";
  import Brand from "../world/day/Brand.svelte";

  /** Walking among people who do not know who is listening. What they say comes from how the town is and from what the player did. */
  const m = $derived(i18n.m.circle.street);
  let data = $state.raw<StoryAnswers["street"]>(null);
  let steps = $state(0);
  $effect(() => {
    circle.follow();
    void ask("street", {}).then((found) => (data = found));
  });
  function heard(voice: VoiceInfo): string {
    const v = m.voices;
    const pick = (list: readonly string[] | undefined) => list?.[(voice.turn + steps) % list.length] ?? "";
    if (voice.about === "service") return pick(v.service[voice.which]);
    if (voice.about === "you") return pick(v.you[voice.mood]);
    if (!("text" in voice)) return pick(v[voice.about]);
    const text = inWords(voice.text);
    return fill(pick(v[voice.about]), { text: text.charAt(0).toLocaleLowerCase() + text.slice(1) });
  }
  const spots = [6, 24, 41, 60, 75, 88];
  async function walk() {
    if (await circle.do({ tale: "walk" })) steps += 1;
  }
</script>

<main>
  <img class="place" src={placePicture("square", Math.min(2, data?.hour ?? 0), 5 + steps)} alt="" />
  <div class="shade"></div>
  <Brand title={data ? game.name(data.town) : m.title} text={`${format().weekday(asDate(game.day ?? 0))}. ${m.sub}`}>
    <Button href="#/desk">{m.back}</Button>
  </Brand>
  <h1 class="hidden">{m.title}</h1>
  <ul class="walk">
    {#each data?.voices ?? [] as voice, k (k)}
      <li style:left={`${spots[k]}%`} class={{ far: k % 2 }}>
        <p class="t-control-large">{heard(voice)}</p>
        <img
          src={facePicture(faceKey({ ...voice.who, seed: voice.who.id, bare: true, plain: true }), 300)}
          alt={voice.who.name}
        />
        <span class="t-detail">{voice.who.name}, {voice.who.age}</span>
      </li>
    {/each}
  </ul>
  <footer>
    <div class="known">
      <span class="t-lead">{m.known}</span>
      {#if data?.known.length}
        <div class="row">
          {#each data.known.slice(-4) as one (one.bond.person.id)}<Face bond={one.bond} />{/each}
        </div>
      {:else}<span class="t-base muted">{m.empty}</span>{/if}
    </div>
    <div class="act">
      <Button size="hero" busy={circle.busy} disabled={(data?.hour ?? 3) >= 3} onclick={walk}>{m.walk}</Button>
      <span class="t-detail">{m.walkText}</span>
    </div>
  </footer>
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
    background: linear-gradient(0deg, var(--bg) 14%, transparent 52%);
  }

  .hidden {
    position: absolute;
    clip-path: inset(50%);
  }

  .walk {
    position: relative;
    flex: 1;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: absolute;
    bottom: 0;
    width: 15%;
    min-width: 160px;
    transform: translateX(-20%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-6);
  }

  .far {
    bottom: 14%;
    scale: 0.88;
  }

  li img {
    width: 100%;
    max-width: 190px;
  }

  li p {
    margin: 0;
    padding: var(--space-10) var(--space-14);
    color: var(--bg);
    background: var(--ink);
    border-radius: var(--radius-card);
    line-height: 1.3;
  }

  footer {
    position: relative;
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--space-26);
    padding: var(--space-20) var(--space-40) var(--space-40);
    background: var(--bg);
  }

  .known,
  .act {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .act {
    align-items: flex-end;
    color: var(--body);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-12) var(--space-26);
  }
</style>
