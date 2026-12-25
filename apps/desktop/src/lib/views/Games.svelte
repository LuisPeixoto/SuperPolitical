<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { Answers, Day, SavedGame } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import { faceKey } from "../ui/face.ts";
  import Icon from "../ui/Icon.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Tag from "../ui/Tag.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { version } from "../version.ts";
  import { date } from "../world/text.ts";

  /** The games of this computer: open, copy, go back in time and delete (REL-04, NF-05). */
  const m = $derived(i18n.m.games);
  let games = $state.raw<SavedGame[] | null>(null);
  let chosen = $state<string | null>(null);
  let deleting = $state.raw<SavedGame | null>(null);
  let busy = $state(false);
  let health = $state.raw<Answers["check"] | null>(null);
  let copies = $state.raw<Day[]>([]);
  let back = $state<Day | null>(null);

  const load = async () => (games = await ask("games", {}));
  $effect(() => {
    void game.saved;
    void load();
  });
  const one = $derived(games?.find((some) => some.id === chosen) ?? games?.find((some) => some.open) ?? games?.[0]);
  const current = $derived(one !== undefined && one.id === game.id);
  $effect(() => {
    void game.saved;
    if (current) void ask("copies", {}).then((days) => (copies = days));
    else copies = [];
  });
  /** The first day that can be seen again. Of the open game, its first copy. */
  const from = $derived((current && copies.length ? Math.min(...copies) : one?.from) ?? one?.start ?? 0);
  const day = $derived(back ?? one?.day ?? 0);

  async function attempt(work: () => Promise<unknown>, done?: string) {
    busy = true;
    try {
      await work();
      if (done) toasts.show(done, { tone: "positive" });
      await load();
    } catch (error) {
      toasts.show((error as Error).message, { tone: "critical" });
    }
    busy = false;
  }
  const enter = (some: SavedGame) =>
    attempt(async () => {
      if (game.id !== some.id) await game.act("open", { id: some.id });
      [game.selected, game.country, game.town] = [null, null, null];
      location.hash = some.about?.mode === "career" ? "/world" : "/observer";
    });
  const branch = (some: SavedGame, from: Day | null) =>
    attempt(async () => {
      const id = await ask("branch", { id: some.id, day: from });
      if (from !== null) {
        await game.act("open", { id });
        location.hash = some.about?.mode === "career" ? "/world" : "/observer";
      }
    }, m.duplicated);
  const remove = (some: SavedGame) =>
    attempt(async () => {
      deleting = null;
      await ask("delete", { id: some.id });
      if (some.id === game.id) game.pulse = {};
      chosen = null;
    });
  const look = (some: SavedGame) =>
    attempt(async () => {
      if (game.id !== some.id) await game.act("open", { id: some.id });
      await ask("past", { day });
      location.hash = "/history";
    });

  const name = (some: SavedGame) => some.about?.name ?? i18n.m.menu.alone;
  const age = (some: SavedGame) => Math.floor(((some.day ?? 0) - (some.about?.birth ?? 0)) / 365.25);
  function when(seconds: number): string {
    const minutes = Math.max(0, Math.floor((Date.now() / 1000 - seconds) / 60));
    if (minutes < 1) return m.now2;
    if (minutes < 60) return format().plural(m.minutes, minutes);
    if (minutes < 1440) return format().plural(m.hours, Math.floor(minutes / 60));
    return format().plural(i18n.m.time.daysAgo, Math.floor(minutes / 1440));
  }
  const size = (some: SavedGame) => fill(m.size, { size: format().number(Math.max(1, some.size / 1048576)) });
  async function copySeed(text: string) {
    await navigator.clipboard.writeText(text);
    toasts.show(m.copied, { tone: "positive" });
  }
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.sub}>
    {#if game.open}
      <Button variant="primary" {busy} onclick={() => attempt(() => game.act("save", {}), m.saved)}>{m.saveNow}</Button>
    {:else}
      <Button href="#/">{i18n.m.shell.home}</Button>
    {/if}
  </ScreenTitle>
  {#if games && games.length === 0}
    <EmptyState icon="world" title={m.empty} text={m.emptyText}>
      <Button variant="primary" href="#/new">{i18n.m.menu.new}</Button>
    </EmptyState>
  {:else if games}
    <ul>
      {#each games as some (some.id)}
        <li class={{ chosen: some.id === one?.id }}>
          <button
            type="button"
            class="face"
            aria-pressed={some.id === one?.id}
            onclick={() => ([chosen, back, health] = [some.id, null, null])}
          >
            {#if some.about?.looks}
              <Portrait
                person={faceKey({
                  looks: some.about.looks,
                  female: some.about.female ?? true,
                  age: age(some),
                  seed: 0,
                  you: true,
                })}
                name=""
                shape="photo"
                size={120}
                height={148}
                silent
              />
            {:else}
              <span class="planet"><Icon name="world" size={56} /></span>
            {/if}
            <span class="words">
              <strong class="t-card-title">{name(some)}</strong>
              {#if some.problem}
                <span class="t-base problem">{some.problem}</span>
              {:else}
                <span class="t-base">
                  {some.about?.office ? some.about.office.name : (some.about?.town ?? m.alone)}
                </span>
                <span class="t-base muted">{date(some.day ?? 0)}</span>
                <span>
                  <Tag
                    text={some.about?.mode === "career" ? i18n.m.modes.career : i18n.m.modes.observer}
                    tone={some.open ? "you" : "positive"}
                  />
                </span>
              {/if}
            </span>
          </button>
          <div class="foot">
            <span class="t-caption muted">{when(some.when)}, {size(some)}</span>
            <Button
              variant={some.open ? "primary" : "secondary"}
              disabled={Boolean(some.problem)}
              {busy}
              onclick={() => enter(some)}
            >
              {some.open ? m.playing : m.open}
            </Button>
          </div>
        </li>
      {/each}
    </ul>
    {#if one && !one.problem}
      <div class="below">
        <Card>
          <CardTitle title={m.back} note={fill(m.backOf, { name: name(one) })} />
          {#if one.old}
            <p class="t-base body">{fill(m.old, { version })}</p>
          {:else if one.forward}
            <p class="t-base body">{i18n.m.history.noForward}</p>
          {:else}
            <Slider
              label={m.back}
              min={from}
              max={one.day ?? 0}
              value={day}
              text={date(day)}
              disabled={from === one.day}
              oninput={(value) => (back = value)}
            />
            <p class="t-base body">{m.backNote}</p>
            <div class="row">
              <Button {busy} disabled={back === null} onclick={() => look(one)}>{m.onlyLook}</Button>
              <Button {busy} disabled={back === null} onclick={() => branch(one, day)}>{m.playFrom}</Button>
            </div>
          {/if}
        </Card>
        <Card>
          <CardTitle title={m.about} />
          <KeyValues
            rows={[
              { label: m.seed, value: one.about?.seedText ?? one.seed ?? "" },
              { label: m.version, value: one.old ? "0.3.0" : version },
              ...(current
                ? [
                    {
                      label: m.checked,
                      value: health
                        ? health.faults.length
                          ? format().plural(m.faults, health.faults.length)
                          : m.noFaults
                        : m.notChecked,
                      tone: health
                        ? health.faults.length
                          ? ("critical" as const)
                          : ("positive" as const)
                        : ("muted" as const),
                    },
                    { label: m.copies, value: String(copies.length) },
                  ]
                : []),
            ]}
          />
          <div class="row">
            <Button onclick={() => copySeed(one.about?.seedText ?? one.seed ?? "")}>{m.copySeed}</Button>
            {#if current}
              <Button {busy} onclick={() => attempt(async () => (health = await ask("check", {})))}>{m.verify}</Button>
            {/if}
            <Button {busy} onclick={() => branch(one, null)}>{m.duplicate}</Button>
            <Button variant="danger" {busy} onclick={() => (deleting = one)}>{m.remove}</Button>
          </div>
        </Card>
      </div>
    {/if}
  {/if}
</Board>

<Dialog open={deleting !== null} title={m.removeTitle} onclose={() => (deleting = null)}>
  {#if deleting}<p class="t-lead body">
      {fill(m.removeText, { name: name(deleting), date: date(deleting.day ?? 0) })}
    </p>{/if}
  {#snippet actions()}
    <Button onclick={() => (deleting = null)}>{i18n.m.ui.cancel}</Button>
    <Button variant="danger" onclick={() => deleting && remove(deleting)}>{m.remove}</Button>
  {/snippet}
</Dialog>

<style>
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(420px, 1fr));
    gap: var(--gap-cards);
  }

  li {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    overflow: hidden;
  }

  li.chosen {
    border-color: var(--you);
  }

  .face {
    width: 100%;
    border: 0;
    background: none;
    padding: 0;
    display: flex;
    align-items: center;
    gap: var(--space-18);
    text-align: left;
  }

  .planet {
    width: 120px;
    height: 148px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--raised);
    color: var(--positive);
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-width: 0;
    padding: var(--space-10) var(--space-14) var(--space-10) 0;
  }

  .problem {
    color: var(--warning);
  }

  .foot,
  .row {
    display: flex;
    align-items: center;
    gap: var(--space-10);
  }

  .foot {
    justify-content: space-between;
    border-top: 1px solid var(--line);
    padding: var(--space-10) var(--space-14);
  }

  .row {
    flex-wrap: wrap;
    margin-top: auto;
  }

  .below {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(460px, 1fr));
    gap: var(--gap-cards);
  }
</style>
