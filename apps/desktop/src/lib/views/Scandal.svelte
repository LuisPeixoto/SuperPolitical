<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PublicInfo } from "../engine/public.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import Face from "../world/circle/Face.svelte";
  import { date } from "../world/text.ts";

  /** Something that was really done, on its way to everybody: where it is, what each person says of it and what the player can say. */
  const m = $derived(i18n.m.public.scandal);
  const names = $derived(i18n.m.circle.account.names as Record<string, string>);
  /** The engine answered. Before that, nothing is only not known yet. */
  let loaded = $state(false);
  let data = $state.raw<PublicInfo | null>(null);
  $effect(() => {
    circle.follow();
    void ask("public", {}).then((found) => ([data, loaded] = [found, true]));
  });
  const one = $derived(data?.scandals.find((scandal) => scandal.step < 4));
  const past = $derived(data?.scandals.filter((scandal) => scandal.step >= 4) ?? []);
  const says: Tone[] = ["warning", "positive", "critical", "party-2"];
  const ends: Tone[] = ["muted", "positive", "warning", "critical"];
</script>

<Board>
  {#if !loaded}
    <Loading lines={8} />
  {:else if one}
    <ScreenTitle
      title={fill(m.title, { what: names[one.line] ?? one.line })}
      sub={fill(m.since, { day: date(one.since) })}
    >
      <strong class="t-card-title" style:color={tone(one.heat > 2 ? "critical" : one.heat > 0 ? "warning" : "muted")}>
        {m.heat[one.heat]}
      </strong>
    </ScreenTitle>
    <Card>
      <ol>
        {#each m.steps as step, at (at)}
          <li class={{ done: at < one.step, now: at === one.step }}>
            <span class="dot t-lead">{at + 1}</span><strong class="t-lead">{step}</strong>
          </li>
        {/each}
      </ol>
      <p class="t-base">{fill(m.next, { day: date(one.next) })}</p>
    </Card>
    <Card>
      <CardTitle title={m.versions} />
      <div class="people">
        {#each one.versions as version (version.who.person.id)}
          <div class="person">
            <Face bond={version.who} size={64} />
            <strong class="t-lead" style:color={tone(says[version.says]!)}>{m.says[version.says]}</strong>
          </div>
        {/each}
      </div>
    </Card>
    <h2 class="t-card-title">{one.answer ? fill(m.said, { what: m.answers[one.answer]! }) : m.answer}</h2>
    <div class="four">
      {#each [1, 2, 3, 4] as how (how)}
        <Card>
          <CardTitle title={m.answers[how]!} small />
          <p class="t-base">{m.texts[how]}</p>
          <div class="end">
            <Button
              full
              busy={circle.busy}
              disabled={one.answer === 1 || one.answer === how}
              onclick={() => circle.do({ tale: "respond", how }, m.done)}
            >
              {m.answers[how]}
            </Button>
          </div>
        </Card>
      {/each}
    </div>
  {:else}
    <ScreenTitle title={i18n.m.public.nav.scandal} />
    <Card><EmptyState title={m.none} text={m.noneText} icon="news" /></Card>
  {/if}
  {#if past.length}
    <Card>
      <CardTitle title={m.past} />
      {#each past as old (old.line + old.since)}
        <div class="old t-base">
          <strong>{names[old.line] ?? old.line}</strong><span>{date(old.since)}</span>
          <span style:color={tone(ends[old.end]!)}>{m.ends[old.end]}</span>
        </div>
      {/each}
    </Card>
  {/if}
</Board>

<style>
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
  }

  li {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    color: var(--muted);
  }

  li:not(:last-child)::after {
    content: "";
    position: absolute;
    left: 42px;
    right: var(--space-8);
    top: 16px;
    border-top: 2px solid var(--line-strong);
  }

  .dot {
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    border: 2px solid var(--line-strong);
    border-radius: var(--radius-pill);
  }

  .done {
    color: var(--ink);
  }

  .done .dot {
    color: var(--bg);
    background: var(--positive);
    border-color: var(--positive);
  }

  .now {
    color: var(--ink);
  }

  .now .dot {
    color: var(--bg);
    background: var(--you);
    border-color: var(--you);
  }

  .people {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(330px, 1fr));
    gap: var(--space-14);
  }

  .person {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    padding: var(--space-14);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  .four {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--gap-cards);
  }

  .end {
    margin-top: auto;
  }

  p,
  h2 {
    margin: 0;
  }

  p {
    color: var(--body);
  }

  .old {
    display: grid;
    grid-template-columns: 1fr auto 260px;
    gap: var(--space-20);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }
</style>
