<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PublicInfo } from "../engine/public.ts";
  import type { StoryAnswers } from "../engine/story.ts";
  import type { PersonDetails } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import { faceKey, type Mood } from "../ui/face.ts";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import Face from "../world/circle/Face.svelte";
  import NoLife from "./NoLife.svelte";

  /** What the office does to who holds it: the body, the peace, the walls and who still tells the truth. */
  const m = $derived(i18n.m.public.inner);
  let data = $state.raw<PublicInfo | null>(null);
  let around = $state.raw<StoryAnswers["circle"]>(null);
  /** Nobody lives here: there is a world, and no life in it. */
  let empty = $state(false);
  let me = $state.raw<PersonDetails | null>(null);
  $effect(() => {
    circle.follow();
    void Promise.all([ask("public", {}), ask("circle", {}), ask("person", { id: null })]).then(
      (found) => {
        [data, around, me] = found;
        empty = !data || !me;
      },
      () => (empty = true),
    );
  });
  const bad = (value: number): Tone => (value > 66 ? "critical" : value > 38 ? "warning" : "positive");
  const mood = $derived<Mood>(
    !data ? "calm" : data.tired > 62 ? "tired" : data.peace < 35 ? "hurt" : data.tension > 66 ? "afraid" : "calm",
  );
  /** Somebody honest who is not afraid. The higher the office, the fewer they are. */
  const honest = $derived(
    (around?.people ?? [])
      .filter((one) => !one.afraid && one.known > 0 && one.warmth >= 3 && one.key !== "child" && one.key !== "rival")
      .slice(0, 6),
  );
</script>

{#if empty}
  <NoLife />
{:else if !data || !me}
  <Board><Loading lines={8} /></Board>
{:else}
  <Panel width={360} edge="right" label={m.title}>
    <Portrait
      person={faceKey({ looks: me.looks, female: me.female, age: me.age, seed: me.id, mood })}
      name={me.name}
      shape="photo"
      size={320}
      height={360}
    />
    <strong class="t-panel-title">{me.name}</strong>
    <p class="t-lead" style:color={tone((["critical", "warning", "muted", "positive"] as const)[data.health]!)}>
      {m.health[data.health]}
    </p>
    {#if data.ill}<p class="t-base" style:color={tone("critical")}>{m.ills[data.ill]}</p>{/if}
    <Meter
      label={m.tired}
      value={data.tired}
      tone={bad(data.tired)}
      text={i18n.m.play.day[me.female ? "feel" : "feelHe"][Math.min(3, Math.floor(data.tired / 25))]}
    />
    <Meter label={m.peace} value={data.peace} tone={bad(100 - data.peace)} text="" />
    <Meter label={m.tension} value={data.tension} tone={bad(data.tension)} text="" />
  </Panel>
  <Board>
    <ScreenTitle title={m.title} />
    <Card>
      <CardTitle title={m.guard} />
      <p class="t-lead" style:color={tone(bad(data.threat * 30))}>{m.threats[data.threat]}</p>
      <div class="three">
        {#each m.guards as title, guard (guard)}
          <section class={{ on: data.guard === guard }}>
            <strong class="t-card-title">{title}</strong>
            <p class="t-base">{m.guardTexts[guard]}</p>
            <Button
              full
              disabled={data.guard === guard}
              busy={circle.busy}
              onclick={() => circle.do({ tale: "protect", guard })}
            >
              {data.guard === guard ? m.now : m.choose}
            </Button>
          </section>
        {/each}
      </div>
    </Card>
    <Card>
      <CardTitle title={m.true} note={m.trueText} />
      <div class="three">
        {#each honest as bond (bond.person.id)}<a href={`#/person/${bond.person.id}`}>
            <Face {bond} size={64} />
          </a>{:else}
          <p class="t-lead">{m.nobody}</p>
        {/each}
      </div>
    </Card>
  </Board>
{/if}

<style>
  .three {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-14);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    padding: var(--space-16);
    background: var(--bg);
    border: 2px solid var(--line);
    border-radius: var(--radius-card);
  }

  .on {
    border-color: var(--you);
  }

  section p {
    flex: 1;
    color: var(--body);
  }

  p {
    margin: 0;
  }

  a {
    text-decoration: none;
    color: inherit;
  }
</style>
