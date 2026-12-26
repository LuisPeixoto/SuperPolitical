<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import type { RaceDetails } from "../engine/elections.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Meter from "../ui/Meter.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import { tone } from "../ui/types.ts";
  import Answers from "../world/Answers.svelte";
  import { portrait } from "../world/text.ts";
  import { candidateTone, told } from "../world/votes.ts";

  /** Five questions in front of everybody: each answer pleases some, costs others and can be checked (ELE-06). */
  const m = $derived(i18n.m.votes.debate);
  const f = $derived(format());
  let details = $state.raw<RaceDetails | null>(null);
  const campaign = $derived(race.campaign);
  $effect(() => {
    if (!campaign) return;
    void ask("vote", { country: race.career!.country, race: campaign.race }).then((found) => (details = found.race));
  });
  const today = $derived(campaign?.debates.find((one) => one.day === game.day));
  const at = $derived(today?.said.length ?? 0);
  const question = $derived(race.rules?.questions.find((one) => one.number === today?.questions[at]));
  /** Who asks: the others take turns. */
  const candidates = $derived((details?.candidates ?? []).slice(0, 5));
  const others = $derived(candidates.filter((one) => !one.you));
  const asks = $derived(others[at % Math.max(1, others.length)]);
  const shown = $derived([...candidates.filter((one) => one.you), ...others].slice(0, 3));
</script>

{#if !race.known}
  <div class="alone"><Loading lines={8} /></div>
{:else if !campaign || !today || !details}
  <div class="alone">
    <EmptyState main title={m.none} text={m.noneText} icon="elections">
      <Button href="#/campaign">{m.back}</Button>
    </EmptyState>
  </div>
{:else}
  {const line = $derived(today.line)}
  {const last = $derived(line.at(-1)!)}
  <Board>
    <div class="faces">
      {#each shown as one (one.at)}
        <div
          class="face"
          style:border-color={one.you || one.at === asks?.at ? tone(candidateTone(candidates, one.at)) : undefined}
        >
          <Portrait person={portrait(one.person)} name={one.person.name} shape="photo" size={0} height={310} />
          <div>
            <strong class="t-card-title">{one.you ? i18n.m.votes.race.you : one.person.name}</strong>
            <b class="t-title numbers" style:color={tone(candidateTone(candidates, one.at))}>
              {f.number(last[one.at] ?? 50)}
            </b>
          </div>
        </div>
      {/each}
    </div>
    <div class="columns">
      <div class="stack">
        {#if today.done || !question}
          <Card>
            <CardTitle title={m.over} />
            <p class="t-base body">{m.overText}</p>
            <Button variant="primary" href="#/campaign">{m.back}</Button>
          </Card>
        {:else}
          <Card>
            <span class="t-row" style:color={tone(asks ? candidateTone(candidates, asks.at) : "muted")}>
              {asks?.person.name}. {fill(m.round, { at: at + 1, count: today.questions.length })}
            </span>
            <h1 class="t-title">{told(question)}</h1>
          </Card>
          <CardTitle title={m.answer} note={f.plural(m.left, today.questions.length - at)} />
          <Answers {question} busy={race.busy} onsay={(choice) => race.step({ do: "debate", choice })} />
        {/if}
      </div>
      <div class="stack">
        <Card>
          <CardTitle title={m.winning} note={m.live} />
          <LineChart
            label={m.winning}
            series={shown.map((one) => ({
              values: line.length > 1 ? line.map((row) => row[one.at] ?? 50) : [50, 50],
              tone: candidateTone(candidates, one.at),
            }))}
            min={Math.floor(Math.min(...line.flat(), 40) / 10) * 10}
            max={Math.ceil(Math.max(...line.flat(), 60) / 10) * 10}
            ticks={[30, 50, 70]}
            labels={[m.start, m.now]}
            format={(value) => f.number(value)}
            height={170}
          />
        </Card>
        <Card>
          <CardTitle title={m.state} />
          <Meter
            label={m.calm}
            value={today.calm}
            text={f.number(today.calm)}
            tone={today.calm > 45 ? "positive" : "warning"}
          />
          <Meter label={m.ready} value={campaign.knows[3]!} text={f.number(campaign.knows[3]!)} />
          <Meter
            label={m.public}
            value={last[details.you ?? 0] ?? 50}
            text={f.number(last[details.you ?? 0] ?? 50)}
            tone="you"
          />
        </Card>
        <Card>
          <CardTitle title={m.check} />
          {#if today.said.length}
            <Rows items={[...today.said].reverse()} padding={6}>
              {#snippet row(one)}
                {const asked = $derived(race.rules?.questions.find((other) => other.number === one.question))}
                <ItemRow
                  title={told(asked?.answers[one.choice])}
                  tag={one.right ? m.right : m.wrong}
                  tone={one.right ? "positive" : "critical"}
                />
              {/snippet}
            </Rows>
          {:else}<p class="t-detail muted">{m.nothing}</p>{/if}
        </Card>
      </div>
    </div>
  </Board>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .faces {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--gap-cards);
  }

  .face {
    border: 3px solid var(--line);
    border-radius: var(--radius-card);
    overflow: hidden;
    background: var(--panel);
  }

  .face div {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-12);
    padding: var(--space-12) var(--space-16);
  }

  .columns {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(280px, 1fr);
    gap: var(--gap-cards);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    min-width: 0;
  }
</style>
