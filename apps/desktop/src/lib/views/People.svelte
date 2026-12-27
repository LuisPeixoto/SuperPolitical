<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { BondInfo, StoryAnswers } from "../engine/story.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import { circle } from "../stores/circle.svelte.ts";
  import { faceOf } from "../stores/story.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { chances } from "../world/likely.svelte.ts";
  import Face from "../world/circle/Face.svelte";
  import { roleOf, warmthMoods, warmthTones } from "../world/circle/words.ts";

  /** Everybody around the player and what they are to each other, as far as the player knows. */
  const g = $derived(i18n.m.circle);
  const m = $derived(g.web);
  let data = $state.raw<StoryAnswers["circle"]>(null);
  let chosen = $state<number | null>(null);
  let [width, height] = $state([1000, 700]);
  $effect(() => {
    circle.follow();
    void ask("circle", { exact: chances.exact }).then((found) => (data = found));
  });
  /** Whoever was lived with the most is near the middle. */
  const people = $derived(
    [...(data?.people ?? [])].sort((a, b) => b.lived - a.lived || a.since - b.since).slice(0, 22),
  );
  const near = $derived(Math.min(7, people.length));
  function spot(at: number): { x: number; y: number } {
    const inner = at < near;
    const [k, all] = inner ? [at, near] : [at - near, Math.max(1, people.length - near)];
    const angle = (k / all) * 2 * Math.PI - Math.PI / 2 + (inner ? 0.25 : 0);
    const reach = inner ? 0.24 : 0.43;
    return {
      x: width / 2 + Math.cos(angle) * width * reach,
      y: height / 2 - 8 + Math.sin(angle) * (height - 60) * (inner ? 0.26 : 0.43),
    };
  }
  const places = $derived(new Map(people.map((one, at) => [one.person.id, spot(at)])));
  const one = $derived(people.find((bond) => bond.person.id === chosen) ?? people[0]);
  const lines = $derived.by(() => {
    const seen = new Set<string>();
    const all: { a: number; b: number; close: number; hidden: boolean }[] = [];
    for (const { person, ties } of people)
      for (const tie of ties) {
        const key = [person.id, tie.with].sort((a, b) => a - b).join();
        if (seen.has(key) || !places.has(tie.with) || Math.abs(tie.close) < 14) continue;
        seen.add(key);
        all.push({ a: person.id, b: tie.with, close: tie.close, hidden: tie.hidden });
      }
    return all;
  });
  const lineTone = (close: number, hidden: boolean): Tone =>
    hidden ? "party-2" : close > 38 ? "positive" : close > 0 ? "warning" : "critical";
  const about = (bond: BondInfo) =>
    bond.ties
      .filter((tie) => Math.abs(tie.close) >= 14)
      .map((tie) => ({ ...tie, bond: people.find((other) => other.person.id === tie.with) }))
      .filter((tie) => tie.bond);
  async function visit(scene: string) {
    if (one && (await circle.do({ tale: "visit", scene, person: one.person.id }))) location.hash = "/today";
  }
</script>

<div class="web">
  <h1 class="t-title">{m.title}</h1>
  <div class="room" bind:clientWidth={width} bind:clientHeight={height}>
    <svg {width} {height} aria-hidden="true">
      {#each people as bond (bond.person.id)}
        {const at = $derived(places.get(bond.person.id)!)}
        <path
          d="M{width / 2} {height / 2 - 8}L{at.x} {at.y}"
          stroke={tone(warmthTones[bond.warmth]!)}
          stroke-width={bond === one ? 3 : 1.5}
          opacity={bond === one ? 1 : 0.35}
        />
      {/each}
      {#each lines as line (`${line.a} ${line.b}`)}
        {const [a, b] = $derived([places.get(line.a)!, places.get(line.b)!])}
        <path
          d="M{a.x} {a.y}Q{(a.x + b.x) / 2 + (b.y - a.y) * 0.14} {(a.y + b.y) / 2 - (b.x - a.x) * 0.14} {b.x} {b.y}"
          stroke={tone(lineTone(line.close, line.hidden))}
          stroke-width={line.a === one?.person.id || line.b === one?.person.id ? 3.5 : 2}
          stroke-dasharray={line.hidden || line.close < 0 ? "8 7" : undefined}
          fill="none"
        />
      {/each}
      <circle cx={width / 2} cy={height / 2 - 8} r="9" fill={tone("you")} />
    </svg>
    <ul>
      {#each people as bond, at (bond.person.id)}
        {const place = $derived(places.get(bond.person.id)!)}
        <li style:left="{place.x}px" style:top="{place.y}px">
          <button
            type="button"
            aria-pressed={bond === one}
            title={roleOf(bond)}
            onclick={() => (chosen = bond.person.id)}
            data-bond={bond.key}
          >
            <Portrait
              person={faceOf(
                { as: "", person: bond.person, key: bond.key, known: bond.known, title: bond.title },
                warmthMoods[bond.warmth],
              )}
              name={bond.person.name}
              size={at < near ? 72 : 54}
              ring={bond === one ? "you" : warmthTones[bond.warmth]}
              silent
            />
            <span class="t-detail">{bond.person.name.split(" ")[0]}</span>
          </button>
        </li>
      {/each}
    </ul>
  </div>
  <Legend
    items={[
      { label: m.legend[0]!, tone: "positive" },
      { label: m.legend[1]!, tone: "warning" },
      { label: m.legend[2]!, tone: "critical" },
      { label: m.legend[3]!, tone: "party-2" },
    ]}
  />
</div>
<Panel width={420} label={m.acts}>
  {#if one}
    <Portrait
      person={faceOf(
        { as: "", person: one.person, key: one.key, known: one.known, title: one.title },
        warmthMoods[one.warmth],
      )}
      name={one.person.name}
      shape="photo"
      size={380}
      height={300}
    />
    <Face bond={one} size={48} />
    <p class="t-base muted">{g.bond.unknown[one.known]}</p>
    <h2 class="t-card-title-small">{m.ties}</h2>
    {#each about(one).slice(0, 4) as tie (tie.with)}
      <div class="tie t-base">
        <span>{tie.bond!.person.name}</span>
        <span style:color={tone(lineTone(tie.close, tie.hidden))}>
          {m.legend[tie.hidden ? 3 : tie.close > 38 ? 0 : tie.close > 0 ? 1 : 2]}
        </span>
      </div>
    {:else}<p class="t-base muted">{m.noTies}</p>{/each}
    <div class="acts">
      <Button full variant="primary" busy={circle.busy} onclick={() => visit("talk")}>{m.talk}</Button>
      <Button full busy={circle.busy} onclick={() => visit("write-letter")}>{m.letter}</Button>
      <Button full busy={circle.busy} onclick={() => visit("meeting")}>{m.meeting}</Button>
      <Button
        full
        busy={circle.busy}
        title={m.confrontText}
        onclick={() => circle.do({ tale: "confront", person: one.person.id })}
      >
        {m.confront}
      </Button>
      <Button full variant="quiet" href={`#/person/${one.person.id}`}>{m.dossier}</Button>
    </div>
  {/if}
</Panel>

<style>
  .web {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    padding: var(--page-padding);
  }

  h1,
  h2,
  p {
    margin: 0;
  }

  .room {
    position: relative;
    flex: 1;
    min-height: 0;
    min-width: 0;
    overflow: hidden;
  }

  svg {
    position: absolute;
    inset: 0;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    position: absolute;
    transform: translate(-50%, -40px);
  }

  li button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-3);
    padding: 0;
    color: var(--ink);
    background: none;
    border: 0;
  }

  li span {
    padding: 0 var(--space-6);
    background: var(--bg);
    border-radius: var(--radius-pill);
  }

  .tie {
    display: flex;
    justify-content: space-between;
    gap: var(--space-12);
  }

  .acts {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }
</style>
