<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { FamilyInfo } from "../engine/supply.ts";
  import type { Mood } from "../ui/face.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import { faceKey } from "../ui/face.ts";
  import Icon from "../ui/Icon.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { date } from "../world/text.ts";

  /** The same six homes, year after year. */
  const m = $derived(i18n.m.supply.families);
  const f = $derived(format());
  let families = $state.raw<FamilyInfo[] | null>(null);
  $effect(() => {
    void game.month;
    void ask("families", {}).then((found) => (families = found ?? []));
  });
  const moods: Mood[] = ["hurt", "tired", "calm", "smile", "laugh"];
  const tones: Tone[] = ["critical", "warning", "muted", "positive", "positive"];
  const face = (who: FamilyInfo["head"], table: number) =>
    faceKey({ ...who, seed: who.id, mood: moods[table], plain: true });
  const surname = (one: FamilyInfo) => `${one.other.name} ${i18n.language === "pt-BR" ? "e" : "and"} ${one.head.name}`;
  const icons = ["character", "society", "works", "social", "elections"];
</script>

<Board>
  <ScreenTitle title={m.title} sub={m.sub} />
  {#if families && !families.length}<EmptyState title={m.none} icon="population" />{/if}
  <div class="homes">
    {#each families ?? [] as one, k (one.head.id)}
      <Card>
        <div class="top">
          <Portrait person={face(one.head, one.table)} name={one.head.name} size={72} silent />
          <Portrait person={face(one.other, one.table)} name={one.other.name} size={72} silent />
          <span class="words">
            <strong class="t-card-title">{surname(one)}</strong>
            <span class="t-detail muted">
              {m.trades[one.trade]}{one.works ? "" : `, ${m.noWork}`}{one.children.length
                ? `, ${f.plural(m.children, one.children.length)}`
                : ""}
            </span>
          </span>
        </div>
        <p class="t-card-title-small quote">{m.voices[one.table]![k % 2]}</p>
        <dl class="t-base">
          <dt class="muted">{m.enters}</dt>
          <dd>{f.percent(one.income)}</dd>
          <dt class="muted">{m.leaves}</dt>
          <dd style:color={one.costs > one.income ? tone("critical") : undefined}>{f.percent(one.costs)}</dd>
        </dl>
        <span class="t-detail muted">{m.ofWage}</span>
        <strong class="t-lead" style:color={tone(tones[one.table]!)}>{m.tables[one.table]}</strong>
        <span class="t-base" style:color={tone(tones[one.view]!)}>{m.views[one.view]}</span>
        {#if !one.school}<span class="t-base" style:color={tone("critical")}>{m.out}</span>{/if}
        <ul>
          {#each one.notes.slice(0, 3) as note, at (at)}
            <li class="t-detail"><span class="muted">{date(note.day)}</span>{m.notes[note.kind]}</li>
          {:else}<li class="t-detail muted">{m.nothing}</li>{/each}
        </ul>
      </Card>
    {/each}
  </div>
  <Card>
    <CardTitle title={m.travels} />
    <ol>
      {#each m.ways as way, at (at)}
        <li><span class="ring"><Icon name={icons[at]!} size={22} /></span><strong class="t-lead">{way}</strong></li>
      {/each}
    </ol>
    <p class="t-base">{m.waysText}</p>
  </Card>
</Board>

<style>
  .homes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--gap-cards);
  }

  .top {
    display: flex;
    align-items: center;
    gap: var(--space-8);
  }

  .words {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding-left: var(--space-8);
    min-width: 0;
  }

  .quote,
  p {
    margin: 0;
  }

  .quote {
    font-weight: 600;
    line-height: 1.35;
  }

  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto 1fr;
    gap: var(--space-6) var(--space-12);
  }

  dd {
    margin: 0;
    text-align: right;
    font-weight: 600;
  }

  ul,
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  ul {
    margin-top: auto;
    border-top: 1px solid var(--line);
    padding-top: var(--space-10);
  }

  ul li {
    display: flex;
    gap: var(--space-10);
  }

  ol {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: var(--space-12);
  }

  ol li {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-8);
    text-align: center;
  }

  .ring {
    width: 52px;
    height: 52px;
    display: grid;
    place-items: center;
    border: 2px solid var(--positive);
    border-radius: var(--radius-pill);
  }
</style>
