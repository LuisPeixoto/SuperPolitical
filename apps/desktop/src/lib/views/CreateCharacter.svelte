<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { TraitsInfo } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { draft } from "../stores/draft.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import ChipSet from "../ui/ChipSet.svelte";
  import { cutsOf, faceKey, type Face } from "../ui/face.ts";
  import Portrait from "../ui/Portrait.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Swatches from "../ui/Swatches.svelte";
  import TextField from "../ui/TextField.svelte";
  import Heading from "../world/Heading.svelte";
  import { belief } from "../world/text.ts";
  import { faceColors } from "../tokens.ts";

  /** Who the player will be (PER-01). The same generator draws every person of the world. */
  const m = $derived(i18n.m.character);
  const words = $derived(i18n.m.traits);
  const POINTS = 360;
  type Ready = { given: string; family: string; female: boolean; age: number; traits: TraitsInfo };
  let ready = $state.raw<Ready[]>([]);
  let number = $state(Math.floor(Math.random() * 1e6));
  const traits = $derived(draft.traits);

  $effect(() => {
    if (draft.town === null || draft.country === null) return void (location.hash = "/new/world");
    const country = draft.country;
    const from = number;
    void Promise.all(
      [0, 1, 2, 3, 4].map((i) => ask("invent", { country, number: from + i, female: i % 2 === 0 })),
    ).then((people) => {
      ready = people;
      if (!draft.traits) use(people[0]!);
    });
  });

  function use(person: Ready) {
    [draft.given, draft.family, draft.female, draft.age] = [person.given, person.family, person.female, person.age];
    draft.traits = structuredClone(person.traits);
    // Who starts in a job of their own already has it as a profession. It can still be changed.
    const own = { business: 9, diplomat: 13 }[draft.office ?? ""];
    if (own !== undefined) draft.traits.profession = own;
  }
  function random() {
    draft.traits = null;
    number = Math.floor(Math.random() * 1e6);
  }
  // The places of the looks, in the order of the engine.
  const at = {
    skin: 0,
    hair: 1,
    cut: 2,
    face: 3,
    eyes: 4,
    eyeColor: 5,
    glasses: 6,
    beard: 7,
    earrings: 8,
    clothes: 9,
  } as const;
  function look(name: keyof typeof at, value: number) {
    if (draft.traits) draft.traits.looks[at[name]] = value;
  }
  function sex(female: boolean) {
    draft.female = female;
    look("cut", 0);
    look(female ? "beard" : "earrings", 0);
  }
  const face = $derived<Face>({
    looks: traits?.looks ?? [],
    female: draft.female,
    age: draft.age,
    seed: 0,
    you: true,
  });
  const cuts = $derived(cutsOf(draft.female));
  const third = (value: number) => (value < 34 ? 0 : value > 66 ? 2 : 1);
  const details = $derived(
    traits
      ? [
          ...(traits.looks[at.glasses] ? ["glasses"] : []),
          ...(draft.female && traits.looks[at.earrings] ? ["earrings"] : []),
          ...(!draft.female && traits.looks[at.beard] ? ["beard"] : []),
        ]
      : [],
  );
  function detail(chosen: string[]) {
    look("glasses", chosen.includes("glasses") ? 1 : 0);
    if (draft.female) look("earrings", chosen.includes("earrings") ? 1 : 0);
    else look("beard", chosen.includes("beard") ? traits?.looks[at.beard] || 2 : 0);
  }
  const spent = $derived(traits ? traits.skills.reduce((sum, value) => sum + value, 0) : 0);
  const left = $derived(POINTS - spent);
  function skill(index: number, value: number) {
    if (!draft.traits) return;
    const others = spent - draft.traits.skills[index]!;
    draft.traits.skills[index] = Math.max(0, Math.min(100, value, POINTS - others));
  }
  // Offices reached by vote. A minister is chosen by somebody else, and nobody begins below the age of the law.
  void power.load().catch(() => {});
  const offices = $derived((power.rules?.offices ?? []).filter((one) => one.elected));
  const office = $derived(offices.find((one) => one.id === draft.office));
  const young = $derived(office !== undefined && draft.age < office.least);
  const starts = $derived([
    { value: "", label: i18n.m.start.none },
    ...offices.map(({ id }) => ({
      value: id,
      label: i18n.m.offices[id as keyof typeof i18n.m.offices][draft.female ? 0 : 1]!,
    })),
  ]);
  const named = $derived(draft.given.trim() !== "" && draft.family.trim() !== "");
</script>

<div class="page">
  <Heading title={m.title} sub={m.sub}><Button onclick={random}>{m.random}</Button></Heading>
  {#if traits}
    <main>
      <section class="looks">
        <h2 class="t-panel-title">{m.looks}</h2>
        <Chips
          label={m.sex}
          options={[
            { value: "f", label: m.female },
            { value: "m", label: m.male },
          ]}
          value={draft.female ? "f" : "m"}
          onchange={(value) => sex(value === "f")}
        />
        <Swatches
          label={m.skin}
          option={m.option}
          colors={faceColors.skin.map(([base]) => base)}
          value={traits.looks[at.skin]!}
          onchange={(value) => look("skin", value)}
        />
        <Swatches
          label={m.hair}
          option={m.option}
          colors={faceColors.hair.slice(0, 5).map(([base]) => base)}
          value={traits.looks[at.hair]!}
          onchange={(value) => look("hair", value)}
        />
        <div class="group">
          <span class="t-base muted">{m.cut}</span>
          <Chips
            label={m.cut}
            options={cuts.map((cut) => ({ value: cut as string, label: m.cuts[cut] }))}
            value={cuts[traits.looks[at.cut]! % cuts.length]!}
            onchange={(cut) => look("cut", cuts.indexOf(cut as (typeof cuts)[number]))}
          />
        </div>
        <Slider
          label={m.age}
          value={draft.age}
          min={18}
          max={80}
          text={format().plural(m.years, draft.age)}
          oninput={(age) => (draft.age = age)}
        />
        <Slider
          label={m.face}
          value={traits.looks[at.face]!}
          text={m.faces[third(traits.looks[at.face]!)]!}
          oninput={(value) => look("face", value)}
        />
        <Slider
          label={m.eyes}
          value={traits.looks[at.eyes]!}
          text={m.eyesAre[third(traits.looks[at.eyes]!)]!}
          oninput={(value) => look("eyes", value)}
        />
        <div class="group">
          <span class="t-base muted">{m.details}</span>
          <ChipSet
            label={m.details}
            options={(draft.female ? (["glasses", "earrings"] as const) : (["glasses", "beard"] as const)).map(
              (value) => ({
                value: value as string,
                label: m[value],
              }),
            )}
            values={details}
            onchange={detail}
          />
        </div>
        <Swatches
          label={m.clothes}
          option={m.option}
          colors={faceColors.clothes}
          value={traits.looks[at.clothes]!}
          onchange={(value) => look("clothes", value)}
        />
      </section>
      <section class="picture">
        <div class="frame">
          <Portrait
            person={faceKey(face)}
            name={`${draft.given} ${draft.family}`}
            shape="photo"
            size={0}
            height={620}
          />
        </div>
        <div class="ready">
          {#each ready as person, i (i)}
            <button
              type="button"
              aria-label={`${person.given} ${person.family}`}
              title={`${person.given} ${person.family}`}
              onclick={() => use(person)}
            >
              <Portrait
                person={faceKey({ looks: person.traits.looks, female: person.female, age: person.age, seed: i + 1 })}
                name=""
                shape="photo"
                size={0}
                height={100}
                silent
              />
            </button>
          {/each}
        </div>
        <p class="t-base body">{m.ready}</p>
      </section>
      <section class="who">
        <div class="two">
          <TextField label={m.given} bind:value={draft.given} maxlength={40} />
          <TextField label={m.family} bind:value={draft.family} maxlength={40} />
        </div>
        <p class="t-base">
          <span class="muted">{m.home}:</span> <strong>{draft.townName}</strong>, {game.countryName(draft.country ?? 0)}
        </p>
        <div class="two">
          <Select
            label={m.profession}
            options={words.professions.map((names, i) => ({ value: String(i), label: names[draft.female ? 0 : 1]! }))}
            value={String(traits.profession)}
            onchange={(value) => (draft.traits!.profession = Number(value))}
          />
          <Select
            label={m.degree}
            options={words.degrees.map((label, i) => ({ value: String(i), label }))}
            value={String(traits.degree)}
            onchange={(value) => (draft.traits!.degree = Number(value))}
          />
        </div>
        <Select
          label={i18n.m.start.office}
          options={starts}
          value={draft.office ?? ""}
          onchange={(value) => (draft.office = value || null)}
        />
        <p class={["t-detail", { muted: !young, young }]}>
          {#if young}{fill(i18n.m.start.tooYoung, { age: office?.least ?? 18 })}{:else}
            {i18n.m.start.texts[office?.id ?? ""] ?? i18n.m.start.noneText}
          {/if}
        </p>
        <CardTitle title={m.beliefs} />
        <div class="two">
          {#each words.beliefs as label, i (i)}
            <Slider
              {label}
              value={traits.beliefs[i]!}
              text={belief(i, traits.beliefs[i]!)}
              oninput={(value) => (draft.traits!.beliefs[i] = value)}
            />
          {/each}
        </div>
        <CardTitle title={m.strengths} note={format().plural(m.left, Math.max(0, left))} />
        <div class="two">
          {#each words.skills as label, i (i)}
            <Slider
              {label}
              value={traits.skills[i]!}
              text={String(traits.skills[i])}
              oninput={(value) => skill(i, value)}
            />
          {/each}
        </div>
        <CardTitle title={m.goals} note={m.goalsHint} />
        <ChipSet
          label={m.goals}
          options={words.goals.map((label, i) => ({ value: String(i), label }))}
          values={traits.goals.map(String)}
          onchange={(goals) => goals.length > 0 && goals.length <= 3 && (draft.traits!.goals = goals.map(Number))}
        />
        <div class="actions">
          <Button size="large" href="#/new/world">{i18n.m.newGame.back}</Button>
          <Button
            variant="primary"
            size="large"
            full
            disabled={!named || young}
            title={named ? undefined : m.noName}
            href={draft.office === null ? "#/new/past" : "#/creating"}
          >
            {m.begin}
          </Button>
        </div>
      </section>
    </main>
  {/if}
</div>

<style>
  .page {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  main {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  section {
    min-width: 0;
    padding: var(--space-20) var(--space-26);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-16);
  }

  .looks {
    flex: 0 0 420px;
    padding-left: var(--space-40);
    border-right: 1px solid var(--line);
  }

  .picture {
    flex: 6 1 0;
    align-items: center;
    text-align: center;
  }

  .frame {
    width: 100%;
    max-width: 580px;
  }

  .ready {
    width: 100%;
    max-width: 580px;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: var(--space-10);
  }

  .ready button {
    border: 0;
    border-radius: var(--radius-tile);
    padding: 0;
    background: none;
  }

  .ready button:hover {
    outline: 2px solid var(--line-strong);
  }

  .who {
    flex: 8 1 0;
    border-left: 1px solid var(--line);
    padding-right: var(--space-40);
  }

  .young {
    color: var(--critical);
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .two {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: var(--space-12) var(--space-18);
  }

  .actions {
    margin-top: auto;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-10);
  }

  @media (max-width: 1500px) {
    .looks {
      flex-basis: 330px;
      padding-left: var(--space-26);
    }

    .picture {
      flex-basis: 40px;
    }
  }
</style>
