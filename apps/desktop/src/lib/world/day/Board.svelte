<script lang="ts">
  import type { DayCard, StoryInfo } from "../../engine/story.ts";
  import { fill, i18n } from "../../i18n/index.svelte.ts";
  import { asDate, format } from "../../stores/game.svelte.ts";
  import { faceOf, inWords, story } from "../../stores/story.svelte.ts";
  import Button from "../../ui/Button.svelte";
  import Portrait from "../../ui/Portrait.svelte";
  import { placePicture } from "../../ui/place.ts";
  import Tag from "../../ui/Tag.svelte";
  import Brand from "./Brand.svelte";

  /** The morning, the afternoon and the evening. To go to one place is to miss another. */
  let { now, female, desk }: { now: StoryInfo; female: boolean; desk: string } = $props();
  const m = $derived(i18n.m.play.day);
  const slots = $derived(
    [0, 1, 2].map((slot) => now.cards.map((card, at) => ({ ...card, at })).filter((card) => card.slot === slot)),
  );
  const current = $derived(slots.findIndex((cards) => cards.some((card) => card.state === 0)));
  const said = (card: DayCard) => inWords(now.lived.find((one) => one.scene === card.scene)?.said);
  const feel = $derived((female ? m.feel : m.feelHe)[now.tired < 25 ? 0 : now.tired < 50 ? 1 : now.tired < 75 ? 2 : 3]);
  const waiting = <T extends DayCard>(cards: T[]) => cards.filter((card) => card.state === 0);
  const go = (card: number) => void story.do({ tale: "enter", card });
</script>

<main>
  <div class="sky" aria-hidden="true">
    {#each slots as cards, slot (slot)}
      <img
        src={placePicture(cards[0]?.set ?? (slot === 2 ? "home" : "square"), slot, slot + 2)}
        alt=""
        class={{ past: slot < current }}
      />
    {/each}
  </div>
  <Brand title={`${format().weekday(asDate(now.day))}, ${format().date(asDate(now.day))}`} text={feel ?? ""}>
    {#if now.strength !== null}<span class="t-lead">{fill(m.strength, { value: now.strength })}</span>{/if}
    <Button href={desk}>{m.work}</Button>
  </Brand>
  <div class="day">
    {#each slots as cards, slot (slot)}
      <section class={{ now: slot === current }} aria-label={m.slots[slot]}>
        <header>
          <span class="t-card-title">{m.slots[slot]}</span>
          <h2 class="t-display-small">
            {cards.length ? inWords((waiting(cards)[0] ?? cards[0]!).title) : m.empty[slot]}
          </h2>
        </header>
        {#if cards.length}
          <div class="card">
            {#each cards.filter((card) => card.state !== 0) as card (card.at)}
              <div class="done">
                <div class="tag">
                  <Tag tone={card.state === 1 ? "positive" : "muted"} text={card.state === 1 ? m.done : m.missed} />
                </div>
                <p class="t-panel-title">{card.state === 1 ? said(card) : inWords(card.title)}</p>
              </div>
            {/each}
            {#if slot === current}
              {#if waiting(cards).length > 1}<p class="t-control-large either">{m.either}</p>{/if}
              {#each waiting(cards) as card (card.at)}
                <button type="button" disabled={story.busy} onclick={() => go(card.at)} data-card={card.scene}>
                  {#if card.cast[0]}
                    <Portrait
                      person={faceOf(card.cast[0])}
                      name={card.cast[0].person.name}
                      shape="photo"
                      size={92}
                      height={108}
                      silent
                    />
                  {/if}
                  <span>
                    <strong class="t-card-title">{inWords(card.title)}</strong>
                    <small class="t-control-large">{inWords(card.teaser)}</small>
                  </span>
                </button>
              {/each}
              <div class="pass">
                <Button variant="quiet" busy={story.busy} onclick={() => story.do({ tale: "pass" })}>{m.pass}</Button>
              </div>
            {:else if waiting(cards).length}
              {#each waiting(cards) as card (card.at)}
                <button
                  type="button"
                  class="ahead"
                  disabled={story.busy}
                  onclick={() => go(card.at)}
                  data-card={card.scene}
                >
                  <span>
                    <strong class="t-card-title">{card.pull > 1 ? m.later : inWords(card.title)}</strong>
                    <small class="t-control-large">{inWords(card.teaser)}</small>
                  </span>
                </button>
              {/each}
            {/if}
          </div>
        {/if}
      </section>
    {/each}
  </div>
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

  .sky {
    position: absolute;
    inset: 0;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
  }

  .sky img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 0;
    mask-image: linear-gradient(var(--ink) 46%, transparent 82%);
  }

  .sky::after {
    content: "";
    position: absolute;
    inset: 0 0 58%;
    background: linear-gradient(var(--overlay) 40%, transparent);
  }

  .past {
    filter: brightness(0.6) saturate(0.6);
  }

  .day {
    position: relative;
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
  }

  section {
    min-width: 0;
    min-height: 0;
    padding: 5vh var(--space-40) 5vh;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--space-20);
  }

  header h2 {
    margin: var(--space-8) 0 0;
    font-size: clamp(var(--size-title-side), 2.1vw, var(--size-display-small));
    font-weight: 800;
    line-height: 1.08;
    text-wrap: balance;
  }

  section > header > span {
    font-weight: 600;
  }

  .card {
    min-height: 40%;
    max-height: 74%;
    overflow-y: auto;
    padding: var(--space-20);
    border-radius: var(--radius-figure);
    border: 2px solid transparent;
    background: var(--overlay);
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  .now .card {
    border-color: var(--you);
  }

  p {
    margin: 0;
  }

  .either {
    color: var(--body);
  }

  .done {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-10);
  }

  .tag {
    display: flex;
  }

  .done p {
    font-weight: 600;
    line-height: 1.3;
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-16);
    padding: var(--space-12);
    text-align: left;
    color: var(--ink);
    background: transparent;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-card);
    transition:
      border-color var(--motion-fast) var(--easing),
      background var(--motion-fast) var(--easing);
  }

  button:hover {
    border-color: var(--ink);
    background: var(--raised);
  }

  button span {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  button strong {
    font-weight: 600;
    line-height: 1.25;
  }

  small {
    color: var(--body);
    font-weight: 400;
    line-height: 1.35;
  }

  .ahead {
    border-color: transparent;
    padding: var(--space-8);
  }

  .pass {
    margin-top: auto;
  }
</style>
