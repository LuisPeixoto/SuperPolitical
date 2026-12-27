<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { BondInfo, StoryAnswers } from "../engine/story.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { inWords } from "../stores/story.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { chances } from "../world/likely.svelte.ts";
  import { debt, roleOf } from "../world/circle/words.ts";
  import { date, portrait } from "../world/text.ts";

  /** What the player said they would do, who owes what, what each group says and what was defended before. */
  const m = $derived(i18n.m.circle.promises);
  const g = $derived(i18n.m.circle);
  let data = $state.raw<StoryAnswers["circle"]>(null);
  $effect(() => {
    circle.follow();
    void ask("circle", { exact: chances.exact }).then((found) => (data = found));
  });
  const over = $derived(data?.promises.filter((one) => one.state !== 0) ?? []);
  const kept = $derived(
    over.length ? Math.round((over.filter((one) => one.state === 1).length / over.length) * 100) : null,
  );
  const order = $derived(
    [...(data?.promises ?? [])]
      .sort((a, b) => Math.min(a.state, 1) - Math.min(b.state, 1) || a.due - b.due)
      .slice(0, 8),
  );
  const states: Tone[] = ["warning", "positive", "critical"];
  const moods: Tone[] = ["critical", "warning", "muted", "positive", "positive"];
  const favours = $derived<[string, BondInfo[]][]>([
    [m.theyOwe, (data?.people ?? []).filter((one) => one.owed > 4).sort((a, b) => b.owed - a.owed)],
    [m.youOwe, (data?.people ?? []).filter((one) => one.owed < -4).sort((a, b) => a.owed - b.owed)],
  ]);
</script>

<Board>
  <ScreenTitle title={m.title}>
    {#if kept !== null}
      <span class="kept">
        <span class="t-caption muted">{m.kept}</span><strong class="t-figure">{format().percent(kept)}</strong>
      </span>
    {/if}
  </ScreenTitle>
  <div class="grid">
    <Card>
      <CardTitle title={m.open} />
      {#if order.length}
        <table>
          <thead class="t-caption muted">
            <tr>
              <th scope="col">{m.to}</th><th scope="col">{m.what}</th><th scope="col">{m.due}</th><th scope="col">
                {m.state}
              </th>
            </tr>
          </thead>
          <tbody>
            {#each order as one, k (k)}
              <tr>
                <td>
                  <span class="who">
                    <Portrait person={portrait(one.to)} name={one.to.name} size={42} silent />{one.to.name}
                  </span>
                </td>
                <td>{inWords(one.text)}</td>
                <td style:color={one.state === 0 && one.due - (game.day ?? 0) < 15 ? tone("critical") : undefined}>
                  {one.state === 0
                    ? format().plural(g.desk.left, Math.max(0, one.due - (game.day ?? 0)))
                    : date(one.due)}
                </td>
                <td><span class="tag"><Tag text={m.states[one.state]!} tone={states[one.state]} /></span></td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <EmptyState title={m.none} text={m.noneText} icon="laws" />
      {/if}
    </Card>
    <Card>
      <CardTitle title={m.favours} />
      {#each favours as [title, people] (title)}
        <span class="t-caption muted">{title}</span>
        {#each people.slice(0, 4) as one (one.person.id)}
          <a class="who" href={`#/person/${one.person.id}`}>
            <Portrait person={portrait(one.person)} name={one.person.name} size={42} silent />
            <span class="grow">
              <strong class="t-row">{one.person.name}</strong><span class="t-detail muted">{roleOf(one)}</span>
            </span>
            <span class="t-base" style:color={tone(one.owed > 0 ? "positive" : "warning")}>{debt(one.owed)}</span>
          </a>
        {:else}<p class="t-base muted">{m.nobody}</p>{/each}
      {/each}
    </Card>
    <Card>
      <CardTitle title={m.groups} />
      <ul>
        {#each data?.groups ?? [] as group (group.id)}
          <li>
            <span class="t-row">{g.groups[group.id]}</span>
            <span class="t-base" style:color={tone(moods[group.mood]!)}>
              {g.moods[group.mood]}{group.value === null ? "" : ` (${format().signed(group.value)})`}
            </span>
          </li>
        {/each}
      </ul>
    </Card>
    <Card>
      <CardTitle title={m.stances} />
      {#if data?.stances.length}
        <ul>
          {#each data.stances as one (one.topic)}
            <li>
              <span class="t-row">{g.topics[one.topic]}</span>
              <span class="t-base">
                {one.side > 0 ? m.for : m.against}, {date(one.day)}
                {#if one.turned}<span style:color={tone("warning")}>
                    ({format().plural(m.turned, one.turned)})
                  </span>{/if}
              </span>
            </li>
          {/each}
        </ul>
      {:else}<p class="t-base muted">{m.noStance}</p>{/if}
    </Card>
  </div>
</Board>

<style>
  .grid {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1.7fr) minmax(320px, 1fr);
    grid-auto-rows: minmax(min-content, 1fr);
    gap: var(--gap-cards);
  }

  .kept {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--size-lead);
  }

  th {
    text-align: left;
    padding: 0 var(--space-12) var(--space-8) 0;
    font-weight: 400;
  }

  td {
    padding: var(--space-10) var(--space-12) var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  .tag {
    display: inline-flex;
  }

  .who {
    display: flex;
    align-items: center;
    gap: var(--space-10);
    text-decoration: none;
    color: inherit;
  }

  .grow {
    flex: 1;
    display: flex;
    flex-direction: column;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    justify-content: space-between;
    gap: var(--space-12);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  p {
    margin: 0;
  }
</style>
