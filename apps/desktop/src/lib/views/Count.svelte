<script lang="ts">
  import Hemicycle from "../charts/Hemicycle.svelte";
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import type { RaceDetails, VoteDetails } from "../engine/elections.ts";
  import { follow } from "../engine/follow.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { partyName, power } from "../stores/power.svelte.ts";
  import { race as mine } from "../stores/race.svelte.ts";
  import Bar from "../ui/Bar.svelte";
  import { institutions } from "../stores/institutions.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import SegmentedBar from "../ui/SegmentedBar.svelte";
  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import { tone } from "../ui/types.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { axis } from "../world/economy.ts";
  import { officeOf } from "../world/news.ts";
  import { date, people, portrait } from "../world/text.ts";
  import { candidateTone, pollLines } from "../world/votes.ts";

  /** The night of a vote: the count, place by place, who goes on and what the new parliament looks like (ELE-08, ELE-09). */
  let { number }: { number: number | null } = $props();
  const m = $derived(i18n.m.votes.count);
  const f = $derived(format());
  let data = $state.raw<VoteDetails | null>(null);
  const followVote = follow<VoteDetails>((found) => (data = found));
  $effect(() => {
    void [game.day, power.changed];
    const question = { country: game.subject, race: number };
    followVote(JSON.stringify(question), () => ask("vote", question));
  });
  /** How much of the count is on screen. It starts from the end; the player can watch it again. */
  let shown = $state<number | null>(null);
  let timer: ReturnType<typeof setInterval> | undefined;
  function watch(steps: number) {
    clearInterval(timer);
    shown = 0;
    timer = setInterval(() => {
      shown = (shown ?? 0) + 1;
      if (shown >= steps) {
        clearInterval(timer);
        shown = null;
      }
    }, 450);
  }
  $effect(() => () => clearInterval(timer));
  const round = (one: RaceDetails) => one.rounds.at(-1);
  const system = (one: RaceDetails) => m.systems[one.system.head as "TwoRounds"] ?? "";
</script>

{#if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data.race}
  <div class="alone">
    <EmptyState main title={m.none} text={i18n.m.votes.race.nobody} icon="elections"><CountryPicker /></EmptyState>
  </div>
{:else}
  {const one = $derived(data.race)}
  {const last = $derived(round(one))}
  {const point = $derived(shown === null || !last ? null : (last.line[shown] ?? null))}
  {const share = $derived((runner: number) => (point ? point[runner + 1]! / 10 : (last?.shares[runner] ?? 0)))}
  {const order = $derived(
    last
      ? last.runners
          .map((at, runner) => ({ who: one.candidates[at]!, runner }))
          .sort((a, b) => share(b.runner) - share(a.runner))
      : one.candidates.map((who, runner) => ({ who, runner })),
  )}
  {const best = $derived(order[0])}
  <div class="screen">
    <div class="left">
      <div class="stage">
        <WorldMap
          label={m.title}
          layer={last ? "votes" : null}
          only={game.subject}
          selected={{ kind: "country", id: game.subject }}
          focus={one.place.kind === "country"
            ? { kind: "country", id: game.subject }
            : { kind: one.place.kind, id: one.place.id }}
          values={last
            ? new Map(
                last.regions.map((row) => [
                  row.place.id,
                  f.percent(row.shares[last.runners.indexOf(one.you ?? one.best ?? row.best)] ?? row.shares[0]!),
                ]),
              )
            : undefined}
        />
        <div class="title">
          <Panel kind="float">
            <h1 class="t-title">{last ? m.night : m.title}</h1>
            <span class="t-caption muted">
              {fill(m.round, { office: officeOf(one.seat, false), round: Math.max(1, one.rounds.length) })}, {date(
                last?.day ?? one.next,
              )}
            </span>
            {#if last}
              <span class="t-row counted">{m.counted} <b>{f.percent(point ? point[0]! / 10 : 100, 1)}</b></span>
              <Bar value={point ? point[0]! / 10 : 100} tone="ink" />
              {#if last.line.length > 3}<Button size="small" onclick={() => watch(last.line.length)}>
                  {m.play}
                </Button>{/if}
            {/if}
            <Select
              label={m.races}
              hideLabel
              options={data.races.map((line) => ({
                value: String(line.number),
                label: `${officeOf(line.seat, false)}, ${date(line.day)}`,
              }))}
              value={String(one.number)}
              onchange={(value) => (location.hash = `/count/${value}`)}
            />
            <CountryPicker />
          </Panel>
        </div>
      </div>
      {#if last && last.regions.length}
        <div class="table">
          <CardTitle
            title={m.largest}
            note={last.counted ? fill(m.ofPlaces, { count: f.number(last.counted) }) : undefined}
            small
          />
          <Table
            label={m.largest}
            rows={last.regions.slice(0, 5)}
            id={(row) => String(row.place.id)}
            rowHeight={31}
            onopen={(row) => (location.hash = `/region/${row.place.id}`)}
            columns={[
              { key: "place", label: i18n.m.votes.campaign.place, width: 36, text: (row) => game.name(row.place) },
              {
                key: "ahead",
                label: m.ahead,
                width: 34,
                text: (row) => one.candidates[row.best]!.person.name,
                tone: (row) => candidateTone(one.candidates, row.best),
              },
              {
                key: "share",
                label: m.share,
                width: 14,
                align: "right",
                text: (row) => f.percent(row.shares[last.runners.indexOf(row.best)]!),
              },
              { key: "votes", label: m.valid, width: 16, align: "right", text: (row) => people(row.votes) },
            ]}
          />
        </div>
      {:else if last && last.towns.length > 1}
        <div class="table">
          <CardTitle title={m.largest} small />
          <Table
            label={m.largest}
            rows={last.towns.slice(0, 5)}
            id={(row) => String(row.place.id)}
            rowHeight={31}
            columns={[
              { key: "place", label: i18n.m.votes.campaign.place, width: 40, text: (row) => game.name(row.place) },
              {
                key: "ahead",
                label: m.ahead,
                width: 40,
                text: (row) => one.candidates[row.best]!.person.name,
                tone: (row) => candidateTone(one.candidates, row.best),
              },
              { key: "share", label: m.share, width: 20, align: "right", text: (row) => f.percent(row.share) },
            ]}
          />
        </div>
      {/if}
    </div>
    <div class="board">
      <div class="columns">
        <div class="stack">
          <CardTitle title={m.candidates} />
          {#if !last}<p class="t-base muted">{fill(m.waiting, { date: date(one.next) })}</p>{/if}
          {#each order.slice(0, 5) as { who, runner } (who.at)}
            {const color = $derived(candidateTone(one.candidates, who.at))}
            <div class="who">
              <span style:border-color={tone(color)}>
                <Portrait person={portrait(who.person)} name={who.person.name} shape="photo" size={72} height={84} />
              </span>
              <div>
                <p class="line">
                  <strong class="t-card-title-small">{who.you ? i18n.m.votes.race.you : who.person.name}</strong>
                  {#if last}<b class="t-title numbers">{f.percent(share(runner), 1)}</b>{/if}
                </p>
                <p class="line t-detail muted">
                  <span>{partyName(who.kind)}</span>
                  {#if last && !point}<span>{fill(m.votes, { value: f.compact(last.votes[runner]!) })}</span>{/if}
                </p>
                {#if last}<Bar value={share(runner)} tone={color} />{/if}
                {#if one.best === who.at}<span class="t-detail" style:color={tone("positive")}>{m.elected}</span>
                {:else if one.next !== one.day && one.best === null && last && order
                    .slice(0, 2)
                    .some((other) => other.who.at === who.at)}
                  <span class="t-detail" style:color={tone("warning")}>{m.toRunoff}</span>{/if}
              </div>
            </div>
          {/each}
          {#if last}
            <div class="figures">
              <Figure label={m.blank} value={f.percent(last.blankShare, 1)} size="small" />
              <Figure label={m.absent} value={f.percent(last.absentShare, 1)} size="small" />
            </div>
          {/if}
          {#if one.moves}
            <Card>
              <CardTitle
                title={fill(m.moves, { name: one.candidates[one.moves.from]!.person.name })}
                note={m.estimate}
                small
              />
              <SegmentedBar
                label={m.estimate}
                showLabels
                parts={[
                  ...one.moves.to.map(([at, part]) => ({
                    value: part,
                    tone: candidateTone(one.candidates, at),
                    label: `${one.candidates[at]!.you ? i18n.m.votes.race.you : one.candidates[at]!.person.name.split(" ")[0]} ${part}%`,
                  })),
                  { value: one.moves.blank, tone: "undecided", label: `${m.white} ${one.moves.blank}%` },
                ]}
              />
              {#if one.you !== null && last?.runners.includes(one.you)}
                {const from = $derived(one.moves.from)}
                {#if one.allies.includes(from)}<p class="t-detail muted">{m.asked}</p>{:else}
                  <Button
                    variant="primary"
                    busy={mine.busy}
                    onclick={() =>
                      mine.step(
                        { do: "ally", candidate: from },
                        fill(m.called, { name: one.candidates[from]!.person.name }),
                      )}
                  >
                    {m.call}
                  </Button>
                {/if}
              {/if}
            </Card>
          {/if}
          {#if one.mine}
            <Card>
              <CardTitle title={m.list} small />
              <Figure label={m.valid} value={f.number(one.mine.votes)} />
              <p class="t-base body">
                {fill(m.rank, { rank: one.mine.rank, won: one.mine.won, seats: one.mine.seats })}
              </p>
            </Card>
          {/if}
          {#if one.yours && mine.career?.transition}<Button variant="primary" href="#/transition">
              {m.transition}
            </Button>{/if}
          {#if one.you !== null && one.best !== null && one.best !== one.you}
            {#if one.recount === null}
              <Button busy={mine.busy} onclick={() => mine.step({ do: "contest" })}>{m.contest}</Button>
            {:else}<p class="t-detail muted">{one.recount ? m.turned : m.contested}</p>{/if}
            <p class="t-detail muted">{i18n.m.institutions.count.fraudText}</p>
            <Button
              busy={institutions.busy}
              onclick={() => institutions.do({ watch: "fraud" }, i18n.m.institutions.count.asked)}
            >
              {i18n.m.institutions.count.fraud}
            </Button>
          {/if}
        </div>
        <div class="stack">
          {#if one.polls.length > 1}
            {const lines = $derived(pollLines(one.polls, one.candidates.length))}
            {const top = $derived(order.slice(0, 3).map(({ who }) => who.at))}
            {const marks = $derived(axis([0, ...top.flatMap((at) => lines[at]!)]))}
            <CardTitle title={m.polls} />
            <LineChart
              label={m.polls}
              series={top.map((at) => ({ values: lines[at]!, tone: candidateTone(one.candidates, at) }))}
              min={0}
              max={marks.max}
              ticks={marks.ticks}
              labels={[one.polls[0]!, one.polls.at(-1)!].map((poll) => f.monthShort(asDate(poll.day)))}
              format={(value) => f.percent(value)}
              height={170}
            />
          {/if}
          {#if last && best}
            <CardTitle
              title={fill(m.who, {
                name: one.you !== null && last.runners.includes(one.you) ? i18n.m.votes.race.you : best.who.person.name,
              })}
              note={m.by}
            />
            {const runner = $derived(
              one.you !== null && last.runners.includes(one.you) ? last.runners.indexOf(one.you) : best.runner,
            )}
            <Bars
              most={100}
              tone={candidateTone(one.candidates, last.runners[runner]!)}
              rows={last.crowds.map((row, crowd) => ({
                label: i18n.m.lists.groups[crowd]!,
                value: row[runner]!,
                text: f.percent(row[runner]!),
              }))}
            />
          {/if}
          {#if one.house}
            {const seats = $derived(
              one.house.seats
                .map((count, at) => ({ count, at }))
                .filter((row) => row.count > 0)
                .sort((a, b) => b.count - a.count),
            )}
            {const color = $derived(
              (rank: number) =>
                (["positive", "party-1", "warning", "party-2", "critical", "party-3", "undecided"] as const)[
                  Math.min(rank, 6)
                ]!,
            )}
            <CardTitle title={m.house} />
            <Hemicycle
              label={m.house}
              parts={seats.map((row, rank) => ({ value: row.count, tone: color(rank) }))}
              rows={9}
              seat={5}
            />
            <Legend
              items={seats
                .slice(0, 6)
                .map((row, rank) => ({ label: `${partyName(one.parties[row.at]!)} ${row.count}`, tone: color(rank) }))}
            />
            <p class="t-detail muted">{fill(m.quota, { value: f.compact(one.house.quota) })}</p>
          {/if}
          <KeyValues
            rows={[
              { label: m.rules, value: system(one) },
              { label: i18n.m.votes.race.office[4], value: m.houses[one.system.house] },
            ]}
          />
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .left {
    width: 48%;
    flex: none;
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--line);
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 260px;
  }

  .title {
    position: absolute;
    left: 20px;
    bottom: 20px;
    width: 300px;
  }

  .counted,
  .line {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--space-10);
  }

  .table {
    padding: var(--space-16) var(--space-20);
    border-top: 1px solid var(--line);
  }

  .board {
    flex: 1;
    min-width: 0;
    padding: var(--page-padding);
    overflow-y: auto;
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(290px, 1fr));
    gap: var(--space-26);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
    min-width: 0;
  }

  .who {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-14);
    padding-bottom: var(--space-12);
    border-bottom: 1px solid var(--line);
  }

  .who > span {
    border: 3px solid;
    border-radius: var(--radius-card);
    overflow: hidden;
    display: block;
  }

  .who > div {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    min-width: 0;
  }

  .figures {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-12);
  }

  @media (max-width: 1500px) {
    .left {
      width: 40%;
    }
  }
</style>
