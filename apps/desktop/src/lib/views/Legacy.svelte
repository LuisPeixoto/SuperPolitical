<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { LegacyDetails, PastLife } from "../engine/lives.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { life } from "../stores/life.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import Loading from "../ui/Loading.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import PortraitCard from "../ui/PortraitCard.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { doing, kinOf } from "../world/lives.ts";
  import { story } from "../world/news.ts";
  import { portrait } from "../world/text.ts";

  /** How history remembers who the player was, and who goes on (PER-11, PER-12). */
  const m = $derived(i18n.m.lives.legacy);
  const f = $derived(format());
  let data = $state.raw<LegacyDetails | null>(null);
  const load = () => ask("legacy", {}).then((found) => (data = found));
  // This page has no frame around it, so it asks for the rules by itself.
  void Promise.all([power.load(), life.load()])
    .then(load)
    .catch(() => (location.hash = "/"));

  const year = (day: number) => String(asDate(day).getUTCFullYear());
  /** Meetings and speeches happen every month; what changed the life stays. */
  const everyday = [94];
  const lived = $derived([...(data?.life ?? [])].filter((one) => !everyday.includes(one.kind)).reverse());
  const moments = $derived.by(() => {
    const told = lived.map((event, at, all) => {
      const { title, tone } = story(event, all[at - 1]);
      return { when: year(event.day), title, tone };
    });
    // The first moments and the last ones: a long life would not fit.
    return told.length > 8 ? [...told.slice(0, 3), ...told.slice(-5)] : told;
  });
  const title = (past: PastLife) => m.titles[past.title]?.[past.person.female ? 0 : 1] ?? "";
  async function play(person: number) {
    if (!(await life.do({ life: "goOn", person }, m.chosen))) return;
    game.home = null;
    location.hash = "/me";
  }
  async function watch() {
    if (await life.do({ life: "watch" })) location.hash = "/observer";
  }
  /** The life as a text, to keep or to show to somebody. */
  async function copy(past: PastLife) {
    const lines = [
      past.person.name,
      fill(m.years, { from: year(past.birth), to: year(past.day), years: past.years }),
      `${title(past)}. ${past.score} ${m.of}`,
      `${m.poverty}: ${f.percent(past.poverty[1], 1)}, ${fill(m.was, { value: f.percent(past.poverty[0], 1) })}`,
      `${m.richer}: ${f.signed(past.richer)}%`,
      `${m.laws}: ${past.laws[0]}, ${f.plural(m.hold, past.laws[1])}`,
      `${m.votes}: ${f.plural(m.wins, past.votes[0])}, ${f.plural(m.losses, past.votes[1])}`,
      ...lived.map((event) => `${year(event.day)}: ${story(event).title}`),
    ];
    await navigator.clipboard.writeText(lines.join("\n"));
    toasts.show(m.copied, { tone: "positive" });
  }
</script>

{#if !data}
  <main class="alone">
    <h1 class="t-title">{m.how}</h1>
    <Loading lines={8} />
  </main>
{:else if !data.past}
  <main class="alone">
    <h1 class="t-title">{m.how}</h1>
    <EmptyState title={m.none} text={m.noneText} icon="character">
      <Button href="#/me">{m.back}</Button>
    </EmptyState>
  </main>
{:else}
  {const past = $derived(data.past)}
  <main>
    <section class="who">
      <Portrait person={portrait(past.person)} name={past.person.name} shape="photo" size={0} height={1000} />
      <div class="name">
        <strong class="t-display-small">{past.person.name}</strong>
        <span class="t-lead">
          {fill(m.years, { from: year(past.birth), to: year(past.day), years: past.years })}
        </span>
      </div>
    </section>
    <div class="page">
      <header>
        <div>
          <p class="t-lead muted">{data.waiting ? m.how : fill(m.howOf, { name: past.person.name })}</p>
          <h1 class="t-display-small">{title(past)}</h1>
        </div>
        <div class="score">
          <strong class="t-display numbers">{past.score}</strong>
          <span class="t-base muted">{m.of}</span>
        </div>
      </header>
      <div class="numbers-of">
        <Card>
          <Figure
            label={m.poverty}
            value={f.percent(past.poverty[1], 1)}
            change={fill(m.was, { value: f.percent(past.poverty[0], 1) })}
            changeTone={past.poverty[1] <= past.poverty[0] ? "positive" : "critical"}
          />
        </Card>
        <Card>
          <Figure
            label={m.richer}
            value={`${f.signed(past.richer)}%`}
            valueTone={past.richer >= 0 ? "positive" : "critical"}
          />
        </Card>
        <Card><Figure label={m.laws} value={f.number(past.laws[0])} change={f.plural(m.hold, past.laws[1])} /></Card>
        <Card>
          <Figure label={m.votes} value={f.plural(m.wins, past.votes[0])} change={f.plural(m.losses, past.votes[1])} />
        </Card>
      </div>
      {#if moments.length}
        <Card>
          <CardTitle title={m.life} />
          <Timeline {moments} label={m.life} />
        </Card>
      {/if}
      {#if data.waiting}
        <h2 class="t-panel-title">{m.next}</h2>
        <ul>
          {#each data.next.slice(0, 3) as one, at (one.person.id)}
            <li class={{ first: at === 0 }}>
              <PortraitCard
                person={portrait(one.person)}
                name={one.person.name}
                role={`${fill(i18n.m.lives.family.line, { kind: kinOf(one), age: one.person.age })}. ${doing(one)}`}
                height={280}
              >
                <span class={["t-base", { mine: at === 0 }]}>
                  {one.inherits.savings === null
                    ? fill(m.inheritsName, { value: one.inherits.name })
                    : fill(m.inherits, { money: f.money(one.inherits.savings, data!.coin ?? "USD") })}
                </span>
                <div class="play">
                  <Button
                    variant={at === 0 ? "primary" : "secondary"}
                    full
                    busy={life.busy}
                    onclick={() => play(one.person.id)}
                  >
                    {fill(m.play, { name: one.person.name.split(" ")[0]! })}
                  </Button>
                </div>
              </PortraitCard>
            </li>
          {/each}
        </ul>
      {/if}
      <div class="actions">
        {#if data.waiting}<Button size="large" busy={life.busy} onclick={watch}>{m.watch}</Button>
        {:else}<Button size="large" href="#/me">{m.back}</Button>{/if}
        <Button size="large" onclick={() => copy(past)}>{m.export}</Button>
        <Button size="large" href="#/">{m.menu}</Button>
      </div>
    </div>
  </main>
{/if}

<style>
  main {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .alone {
    flex: 1;
    padding: var(--page-padding);
    display: flex;
    flex-direction: column;
    gap: var(--space-20);
  }

  .who {
    position: relative;
    flex: none;
    width: 36%;
    overflow: hidden;
  }

  .who :global(.portrait) {
    height: 100% !important;
    border-radius: 0;
  }

  .name {
    position: absolute;
    inset: auto 0 0;
    padding: var(--space-26) var(--space-40);
    background: color-mix(in srgb, var(--bg) 84%, transparent);
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }

  .name span,
  header p {
    font-weight: 400;
  }

  .page {
    flex: 1;
    min-width: 0;
    padding: var(--space-40) var(--space-40) var(--space-26);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-18);
  }

  .page > :global(*) {
    flex: none;
  }

  header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: var(--space-26);
  }

  .score {
    flex: none;
    text-align: right;
    display: flex;
    flex-direction: column;
  }

  .score strong,
  .mine {
    color: var(--you);
  }

  .numbers-of,
  ul {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--gap-cards);
  }

  ul {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  li {
    display: flex;
    border-radius: var(--radius-nav);
    outline-offset: -1px;
  }

  li > :global(*) {
    flex: 1;
  }

  .first {
    outline: 2px solid var(--you);
  }

  .play {
    margin-top: auto;
    padding-top: var(--space-20);
  }

  .actions {
    margin-top: auto;
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-10);
  }
</style>
