<script lang="ts">
  import { untrack } from "svelte";
  import { ask } from "../engine/client.ts";
  import type { TraitsInfo } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { draft } from "../stores/draft.svelte.ts";
  import { asDate, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Chips from "../ui/Chips.svelte";
  import { faceKey, facePicture } from "../ui/face.ts";
  import Brand from "../world/day/Brand.svelte";

  /** Eight lives to begin at once. Whoever wants to choose everything goes to the map or to the mirror. */
  const m = $derived(i18n.m.play.lives);
  const w = $derived(i18n.m.ways);
  interface Life {
    given: string;
    family: string;
    female: boolean;
    age: number;
    traits: TraitsInfo;
    town: { id: number; name: string };
  }
  // One face for each way to live: the profession, the age and what they already know how to do.
  const kinds = [
    {
      way: 0,
      profession: 4,
      age: 29,
      office: null,
      skills: [62, 48, 40, 66, 60, 50],
      number: 3,
      female: true,
      skin: 4,
      hair: 0,
    },
    {
      way: 1,
      profession: 11,
      age: 30,
      office: null,
      skills: [46, 44, 66, 48, 76, 72],
      number: 61,
      female: false,
      skin: 2,
      hair: 1,
    },
    {
      way: 2,
      profession: 2,
      age: 38,
      office: null,
      skills: [60, 56, 50, 80, 66, 54],
      number: 12,
      female: true,
      skin: 1,
      hair: 2,
    },
    {
      way: 3,
      profession: 10,
      age: 31,
      office: null,
      skills: [70, 54, 44, 68, 58, 62],
      number: 24,
      female: true,
      skin: 5,
      hair: 0,
    },
    {
      way: 4,
      profession: 9,
      age: 41,
      office: null,
      skills: [54, 72, 66, 48, 58, 50],
      number: 33,
      female: true,
      skin: 0,
      hair: 2,
    },
    {
      way: 5,
      profession: 4,
      age: 45,
      office: null,
      skills: [80, 56, 50, 54, 60, 66],
      number: 47,
      female: false,
      skin: 4,
      hair: 1,
    },
    {
      way: 6,
      profession: 8,
      age: 36,
      office: null,
      skills: [72, 68, 58, 50, 70, 66],
      number: 52,
      female: false,
      skin: 3,
      hair: 0,
    },
    {
      way: 7,
      profession: 13,
      age: 41,
      office: "diplomat",
      skills: [60, 78, 46, 70, 46, 52],
      number: 90,
      female: true,
      skin: 5,
      hair: 2,
    },
  ] as const;
  let lives = $state.raw<Life[]>([]);
  let chosen = $state(0);
  let hard = $state(1);
  const country = $derived(
    draft.country ??
      game.info?.countries.findIndex((one) => one.code === (i18n.language === "pt-BR" ? "BR" : "US")) ??
      0,
  );
  const year = $derived(asDate(draft.start).getUTCFullYear());

  $effect(() => {
    if (!game.info || country < 0) return;
    const [from, language] = [country, i18n.language];
    void language;
    void ask("cities", { text: "", limit: 40, country: from }).then(async (found) => {
      // Not the largest ones: a life in politics that begins small has somewhere to go.
      const towns = found.rows.slice(Math.min(8, Math.max(0, found.rows.length - 4)));
      lives = await Promise.all(
        kinds.map(async (kind, at) => {
          const one = await ask("invent", { country: from, number: kind.number, female: kind.female });
          one.traits.profession = kind.profession;
          [one.traits.looks[0], one.traits.looks[1]] = [kind.skin, kind.hair];
          one.traits.skills = [...kind.skills];
          one.traits.degree = Math.max(one.traits.degree, 2);
          return { ...one, age: kind.age, town: towns[at % towns.length]! };
        }),
      );
    });
  });
  function take(): void {
    const [life, kind] = [lives[chosen]!, kinds[chosen]!];
    [draft.mode, draft.office, draft.base, draft.scenario] = ["career", kind.office, null, null];
    [draft.way, draft.hard, draft.opening] = [kind.way, hard, null];
    [draft.given, draft.family, draft.female, draft.age] = [life.given, life.family, life.female, life.age];
    [draft.country, draft.town, draft.townName] = [country, life.town.id, life.town.name];
    draft.traits = structuredClone(life.traits);
    location.hash = kind.office ? "/creating" : "/new/past";
  }
  /** A life that begins in the middle of something: a councillor, a governor and somebody who governs by one vote. */
  function start(opening: number): void {
    untrack(() => take());
    [draft.office, draft.opening] = [["councillor", "governor", "head"][opening]!, opening];
    draft.age = Math.max([28, 40, 46][opening]!, draft.age);
    location.hash = "/creating";
  }
  function head(): void {
    untrack(() => take());
    [draft.office, draft.age] = ["head", Math.max(46, draft.age)];
    location.hash = "/creating";
  }
</script>

<main>
  <Brand title={i18n.m.menu.new} text={fill(m.sub, { country: game.countryName(country), year })}>
    <Button href="#/new/world">{m.change}</Button>
  </Brand>
  <section>
    <h1 class="t-display">{m.title}</h1>
    <div class="lives" role="radiogroup" aria-label={m.title}>
      {#each lives as life, k (k)}
        <button type="button" role="radio" aria-checked={k === chosen} onclick={() => (chosen = k)}>
          <img
            src={facePicture(
              faceKey({ looks: life.traits.looks, female: life.female, age: life.age, seed: 0, plain: k === 0 }),
              480,
            )}
            alt=""
          />
          <span class="words">
            <strong class="t-card-title">{m.all[k]![life.female ? 0 : 1]}</strong>
            <span class="t-lead">{m.all[k]![2]}</span>
            <span class="t-detail">{life.given} {life.family}, {life.town.name}</span>
          </span>
        </button>
      {/each}
    </div>
    <div class="starts">
      <strong class="t-card-title">{w.starts.title}</strong>
      {#each w.starts.all as [name, text], opening (name)}
        <button type="button" disabled={!lives.length} onclick={() => start(opening)}>
          <strong class="t-card-title-small">{name}</strong><span class="t-base">{text}</span>
        </button>
      {/each}
    </div>
    <footer>
      <Button variant="primary" size="hero" disabled={!lives.length} onclick={take}>{m.go}</Button>
      <Button size="hero" href="#/new/world">{m.zero}</Button>
      <button type="button" class="link t-control-large" disabled={!lives.length} onclick={head}>{m.head}</button>
      <span class="hard">
        <Chips
          label={w.calling.hard}
          options={w.calling.levels.map((label, at) => ({ value: String(at), label }))}
          value={String(hard)}
          onchange={(level) => (hard = Number(level))}
        />
      </span>
    </footer>
  </section>
</main>

<style>
  main {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--bg);
    overflow-y: auto;
  }

  section {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 3vh;
    padding: 5vh 5% 5vh;
  }

  .lives {
    flex: 1;
    min-height: 320px;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    grid-auto-rows: minmax(210px, 1fr);
    gap: var(--space-14);
  }

  .lives button {
    position: relative;
    overflow: hidden;
    padding: 0;
    text-align: left;
    color: inherit;
    background: var(--panel);
    border: 2px solid var(--line);
    border-radius: var(--radius-figure);
    transition: border-color var(--motion-fast) var(--easing);
  }

  .lives button:hover {
    border-color: var(--ink);
  }

  .lives [aria-checked="true"] {
    border-color: var(--you);
  }

  img {
    position: absolute;
    inset: 0 0 0 auto;
    width: 56%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 20%;
    mask-image: linear-gradient(90deg, transparent, black 34%);
  }

  .words {
    position: absolute;
    inset: auto 38% 0 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-16);
    overflow-wrap: anywhere;
  }

  .words .t-lead {
    font-weight: 400;
  }

  .words .t-detail {
    color: var(--muted);
  }

  .starts {
    display: grid;
    grid-template-columns: auto repeat(3, 1fr);
    gap: var(--space-14);
    align-items: center;
  }

  .starts button {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-14) var(--space-16);
    text-align: left;
    color: var(--ink);
    background: var(--panel);
    border: 2px solid var(--line);
    border-radius: var(--radius-card);
  }

  .starts button:hover:not(:disabled) {
    border-color: var(--you);
  }

  .starts .t-base {
    color: var(--muted);
  }

  .hard {
    margin-left: auto;
  }

  footer {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-14);
  }

  .link {
    padding: var(--space-8);
    color: var(--body);
    font-weight: 400;
    background: none;
    border: 0;
    text-decoration: underline;
    text-underline-offset: 4px;
  }
</style>
