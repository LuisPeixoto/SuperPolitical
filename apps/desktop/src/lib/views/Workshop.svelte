<script lang="ts">
  import { ask, wish } from "../engine/client.ts";
  import type { ScenarioRow } from "../engine/expansion.ts";
  import type { SavedGame } from "../engine/types.ts";
  import type { WeekInfo } from "../engine/ways.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { draft } from "../stores/draft.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import type { Settings } from "../stores/settings.svelte.ts";
  import { shared } from "../stores/shared.svelte.ts";
  import Board from "../shell/Board.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Panel from "../ui/Panel.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Switch from "../ui/Switch.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { inBoth } from "../world/both.ts";
  import { date } from "../world/text.ts";

  /** The challenge of the week, what is on this computer and what friends left on the shelf of their room. */
  let { settings }: { settings: Settings } = $props();
  const m = $derived(i18n.m.ways.shop);
  const medals = $derived(i18n.m.ways.medals);
  const got = $derived(settings.choices.medals);
  const f = $derived(format());
  let week = $state.raw<WeekInfo | null>(null);
  let rows = $state.raw<ScenarioRow[]>([]);
  let games = $state.raw<SavedGame[]>([]);
  let busy = $state(false);
  const room = $derived(shared.room);
  const tries = $derived(games.filter((one) => one.about?.seedText === week?.seed));

  const list = async () => void (rows = (await ask("scenarios", {})).all);
  $effect(() => {
    if (!game.info) return;
    void ask("week", {}).then((found) => (week = found));
    void ask("games", {}).then((found) => (games = found));
    void list().catch(() => {});
    void shared.load().then(() => shared.look());
  });
  async function attempt(work: () => Promise<unknown>, done?: string) {
    busy = true;
    try {
      await work();
      if (done) toasts.show(done, { tone: "positive" });
    } catch (why) {
      toasts.show((why as Error).message, { tone: "warning" });
    }
    busy = false;
  }
  /** Somebody of the country of the week, always the same for the same week. */
  const play = () =>
    attempt(async () => {
      const one = week!;
      const country = one.country ?? 0;
      const { rows: towns } = await ask("cities", { text: "", limit: 1, country });
      const person = await ask("invent", { country, number: 7, female: null });
      const town = towns[0]!;
      [draft.mode, draft.office, draft.base, draft.scenario] = ["career", one.office, null, "week"];
      [draft.given, draft.family, draft.female, draft.age] = [person.given, person.family, person.female, 48];
      [draft.country, draft.town, draft.townName] = [country, town.id, town.name];
      [draft.traits, draft.opening] = [person.traits, one.opening];
      location.hash = "/creating";
    });
  const leave = (one: ScenarioRow) =>
    attempt(async () => {
      const text = JSON.stringify(await ask("scenario", { id: one.id }));
      await shared.ask({ table: "do", deed: { do: "show", text } }, m.left);
    });
  const get = (number: number) =>
    attempt(async () => {
      const text = await wish<string>({ table: "shelf", number });
      await ask("saveScenario", { text });
      await list();
    }, m.got);
</script>

<div class="page">
  <main>
    <Board>
      <ScreenTitle title={m.title} sub={m.sub}>
        <Button href="#/">{i18n.m.shell.home}</Button><Button href="#/scenarios">{m.make}</Button>
      </ScreenTitle>
      {#if week}
        <Card>
          <CardTitle title={m.week} note={fill(m.weekText, { day: date(week.until) })} />
          <strong class="t-screen-title">{inBoth(week.name)}</strong>
          <span class="t-lead">{inBoth(week.story)}</span>
          <div class="line">
            <span class="t-base muted">
              {tries.length ? `${m.tries}: ${tries.map((one) => date(one.day ?? 0)).join(", ")}` : m.noTries}
            </span>
            <Button variant="primary" {busy} disabled={week.country === null || !!room} onclick={play}>{m.play}</Button>
          </div>
        </Card>
      {/if}
      <Card>
        <CardTitle title={m.mine} note={m.safe} />
        {#each rows as one (one.id)}
          <div class="row">
            <span class="words">
              <strong class="t-card-title-small">{one.name}</strong>
              <span class="t-base muted">{one.problem ?? one.story ?? ""}</span>
            </span>
            {#if one.scenes}
              <Switch
                label={m.on}
                hint={f.plural(m.scenes, one.scenes)}
                checked={!!one.on}
                onchange={(on) => attempt(async () => (await ask("turnScenes", { id: one.id, on }), await list()))}
              />
            {/if}
            {#if room && !one.problem}<Button size="small" {busy} onclick={() => leave(one)}>{m.leave}</Button>{/if}
          </div>
        {:else}<p class="t-lead muted">{m.none}</p>{/each}
      </Card>
    </Board>
  </main>
  <Panel width={420} label={m.shelf}>
    <CardTitle title={m.shelf} />
    <p class="t-base muted">{room ? m.shelfText : m.alone}</p>
    {#each room?.shelf ?? [] as one (one.number)}
      <article>
        <strong class="t-card-title-small">{one.name}</strong>
        <span class="t-detail muted">
          {room!.people.find((who) => who.member === one.by)?.name ?? ""}, {f.plural(m.likes, one.likes)}
        </span>
        {#if one.story}<span class="t-base">{one.story}</span>{/if}
        {#if one.hidden}<strong class="t-detail">{m.hidden}</strong>{/if}
        <span class="acts">
          <Button size="small" {busy} onclick={() => get(one.number)}>{m.get}</Button>
          {#if one.by !== room!.me}
            <Button
              size="small"
              onclick={() => shared.ask({ table: "do", deed: { do: "like", number: one.number, on: !one.liked } })}
            >
              {one.liked ? m.unlike : m.like}
            </Button>
            <Button
              size="small"
              disabled={one.reported}
              onclick={() => shared.ask({ table: "do", deed: { do: "report", number: one.number } })}
            >
              {one.reported ? m.reported : m.report}
            </Button>
          {/if}
          {#if room!.host}
            {#if one.hidden}
              <Button
                size="small"
                onclick={() => shared.ask({ table: "order", order: { do: "shelf", number: one.number, stays: true } })}
              >
                {m.stays}
              </Button>
            {/if}
            <Button
              size="small"
              onclick={() => shared.ask({ table: "order", order: { do: "shelf", number: one.number, stays: false } })}
            >
              {m.off}
            </Button>
          {/if}
        </span>
      </article>
    {/each}
    <CardTitle
      title={medals.title}
      note={fill(medals.got, { count: got.length, all: Object.keys(medals.all).length })}
    />
    {#each Object.entries(medals.all) as [id, [name, text]] (id)}
      <div class={["medal", { got: got.includes(id) }]}>
        <strong class="t-lead">{name}</strong><span class="t-detail">{text}</span>
      </div>
    {/each}
    {#if !room}<Button full href="#/shared">{i18n.m.expansion.shared.title}</Button>{/if}
  </Panel>
</div>

<style>
  .page,
  main {
    display: flex;
    flex: 1;
    min-width: 0;
    min-height: 0;
  }

  .page {
    height: 100%;
  }

  .line,
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-14);
  }

  .row,
  article {
    padding: var(--space-12) 0;
    border-top: 1px solid var(--line);
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 220px;
  }

  article {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .medal {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-8) 0;
    color: var(--muted);
    border-top: 1px solid var(--line);
  }

  .medal.got {
    color: var(--ink);
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-6);
  }

  p {
    margin: 0;
  }
</style>
