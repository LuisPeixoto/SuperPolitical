<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { BiographyInfo } from "../engine/regimes.ts";
  import type { SavedGame } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { inWords } from "../stores/story.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Loading from "../ui/Loading.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { coverSvg, savePng } from "../world/cover.ts";
  import { date, portrait } from "../world/text.ts";

  /** The life of the player, written with what was really lived. Any day of it can be lived again another way. */
  const m = $derived(i18n.m.regimes.book);
  const names = $derived(i18n.m.circle.account.names as Record<string, string>);
  /** The engine answered. Before that, nothing is only not known yet. */
  let loaded = $state(false);
  let data = $state.raw<BiographyInfo | null>(null);
  let worlds = $state.raw<SavedGame[]>([]);
  let copies = $state.raw<number[]>([]);
  let busy = $state(false);
  $effect(() => {
    void game.month;
    void ask("biography", {}).then((found) => ([data, loaded] = [found, true]));
    void ask("copies", {}).then(
      (found) => (copies = found),
      () => {},
    );
    void ask("games", {}).then((found) => {
      const own = found.find((one) => one.id === game.id);
      worlds = found.filter(
        (one) =>
          one.id !== game.id && !one.problem && one.about?.seedText && one.about.seedText === own?.about?.seedText,
      );
    });
  });
  const cover = $derived(
    data
      ? coverSvg({
          who: data.who,
          paper: m.paper,
          day: date(data.today),
          title: m.ends[data.ending],
          lines: data.chapters
            .flatMap((chapter) => chapter.scenes)
            .slice(-6)
            .map((one) => `${inWords(one.title)}. ${inWords(one.said)}`),
        })
      : "",
  );
  /** Another game that begins on that day. The one of now is not touched. */
  async function again(day: number) {
    if (!game.id) return;
    busy = true;
    try {
      const id = await ask("branch", { id: game.id, day });
      await game.act("open", { id });
      location.hash = "/today";
    } catch (error) {
      toasts.show((error as Error).message, { tone: "critical" });
    }
    busy = false;
  }
  async function save() {
    await savePng(cover, `${data!.who.name} ${asDate(data!.today).getUTCFullYear()}`);
    toasts.show(m.saved, { tone: "positive" });
  }
  const from = $derived(copies.length ? Math.min(...copies) : null);
</script>

<Board>
  {#if !loaded}
    <Loading lines={8} />
  {:else if data}
    <ScreenTitle title={m.title} sub={m.ends[data.ending]}>
      <Figure label={m.kept} value={format().number(data.promises[0])} />
      <Figure label={m.broke} value={format().number(data.promises[1])} />
      <Figure label={m.done} value={format().number(data.done)} />
    </ScreenTitle>
    {#each [...data.chapters].reverse() as chapter (chapter.year)}
      <Card>
        <CardTitle title={fill(m.chapter, { year: chapter.year })} note={format().plural(m.many, chapter.many)} />
        {#each chapter.scenes as one (one.event)}
          <div class="scene">
            <span class="t-base muted">{date(one.day)}</span>
            <span class="words">
              <strong class="t-card-title-small">{inWords(one.title)}</strong><span class="t-lead">
                {inWords(one.said)}
              </span>
            </span>
            {#if from !== null && one.day >= from && !game.shared}
              <Button size="small" {busy} title={m.againText} onclick={() => again(one.day)}>{m.again}</Button>
            {/if}
          </div>
        {/each}
      </Card>
    {:else}<Card><EmptyState title={m.empty} icon="news" /></Card>{/each}
  {/if}
</Board>
<Panel width={420} label={m.cover}>
  {#if data}
    <img src={`data:image/svg+xml,${encodeURIComponent(cover)}`} alt={m.cover} />
    <Button full onclick={save}>{m.save}</Button>
    {#each [[m.friend, data.friend], [m.enemy, data.enemy]] as const as [title, person] (title)}
      {#if person}<PersonRow person={portrait(person)} name={person.name} role={title} />{/if}
    {/each}
    {#if data.crossed.length}
      <CardTitle title={m.crossed} small />
      {#each data.crossed as line (line)}<p class="t-base">{names[line] ?? line}</p>{/each}
    {/if}
    <CardTitle title={m.worlds} small />
    <p class="t-detail muted">{worlds.length ? m.worldsText : m.noWorlds}</p>
    {#each worlds as one (one.id)}
      <div class="world t-base">
        <strong>{one.about?.name}</strong><span>{date(one.day ?? 0)}</span>
        {#if one.about?.hook}<span class="muted wide">{inWords(one.about.hook)}</span>{/if}
      </div>
    {/each}
  {/if}
</Panel>

<style>
  .scene {
    display: grid;
    grid-template-columns: 150px 1fr auto;
    align-items: center;
    gap: var(--space-20);
    padding: var(--space-12) 0;
    border-top: 1px solid var(--line);
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .words .t-lead {
    font-weight: 400;
    color: var(--body);
  }

  img {
    width: 100%;
    border-radius: var(--radius-tile);
  }

  p {
    margin: 0;
  }

  .world {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--space-4) var(--space-12);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  .wide {
    grid-column: 1 / -1;
  }
</style>
