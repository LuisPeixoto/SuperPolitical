<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import type { ElectorateDetails, SliceName } from "../engine/elections.ts";
  import { follow } from "../engine/follow.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import { faceKey } from "../ui/face.ts";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { axis } from "../world/economy.ts";
  import { people } from "../world/text.ts";
  import { biasOf, candidateTone, first, pollLines, sliceName, told } from "../world/votes.ts";

  /** The people who vote: how each group sees who runs, why, and what the polls find (ELE-04, ELE-05). */
  const m = $derived(i18n.m.votes.electorate);
  const f = $derived(format());
  let by = $state<SliceName>("income");
  let voter = $state(1);
  let data = $state.raw<ElectorateDetails | null>(null);
  let missing = $state(false);
  const followAll = follow<ElectorateDetails>(
    (found) => ([data, missing] = [found, false]),
    () => ([data, missing] = [null, true]),
  );
  $effect(() => {
    void [game.month, power.changed];
    const question = { country: game.subject, by, voter };
    followAll(JSON.stringify(question), () => ask("electorate", question));
  });
  type Row = ElectorateDetails["rows"][number];
  const names = $derived(
    (data?.shown ?? []).map((one) => (one.you ? i18n.m.votes.race.you : one.person.name.split(" ")[0]!)),
  );
</script>

{#if missing}
  <div class="alone">
    <EmptyState title={i18n.m.votes.race.nobody} text="" icon="elections"><CountryPicker /></EmptyState>
  </div>
{:else if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else}
  {const shown = $derived(data.shown)}
  <Board>
    <ScreenTitle
      title={m.title}
      sub={data.real ? fill(m.sub, { voters: people(data.voters), towns: f.number(data.towns) }) : m.imagined}
    >
      <Chips
        label={m.title}
        options={(["income", "age", "school", "region", "work"] as const).map((value) => ({
          value,
          label: m.by[value],
        }))}
        value={by}
        onchange={(value) => (by = value)}
      />
      <CountryPicker />
      {#if race.campaign}
        <Button variant="primary" busy={race.busy} onclick={() => race.step({ do: "poll" }, m.ordered)}>
          {m.order}
        </Button>
      {/if}
    </ScreenTitle>
    <div class="top">
      <Card>
        <CardTitle title={shown[0]?.you ? m.sees : fill(m.seesOther, { name: shown[0]?.person.name ?? "" })} />
        <Table
          label={m.sees}
          rows={data.rows}
          id={(row: Row) => (typeof row.id === "number" ? String(row.id) : `${row.id.kind}${row.id.id}`)}
          rowHeight={38}
          columns={[
            { key: "group", label: m.group, width: 25, text: (row: Row) => sliceName(by, row.id) },
            {
              key: "size",
              label: m.size,
              width: 13,
              align: "right",
              text: (row: Row) => people(row.people),
              sort: (row: Row) => row.people,
            },
            ...shown.map((_, at) => ({
              key: `share${at}`,
              label: names[at]!,
              width: 12,
              align: "right" as const,
              text: (row: Row) => f.percent(row.shares[at]!),
              sort: (row: Row) => row.shares[at]!,
              tone: () => (at === 0 ? candidateTone(shown, shown[0]!.at) : undefined),
            })),
            {
              key: "mood",
              label: m.mood,
              width: 10,
              align: "right",
              text: (row: Row) => f.number(row.mood),
              sort: (row: Row) => row.mood,
            },
            {
              key: "win",
              label: m.win,
              width: 28,
              align: "right",
              text: (row: Row) => told(race.rules?.promises[row.promise ?? -1]),
              tone: () => "positive" as const,
            },
          ]}
        />
      </Card>
      <Card>
        <CardTitle title={m.why} />
        <Bars
          tone={candidateTone(shown, shown[0]?.at ?? 0)}
          rows={data.why.map((one) => ({ label: m.reasons[one.id], value: one.weight, text: f.percent(one.weight) }))}
        />
        <CardTitle title={m.whyNot} />
        <Bars
          tone="critical"
          rows={data.whyNot.map((one) => ({
            label: m.against[one.id],
            value: one.weight,
            text: f.percent(one.weight),
          }))}
        />
      </Card>
    </div>
    <div class="three">
      <Card>
        {const last = $derived([...data.polls].reverse().slice(0, 5))}
        <CardTitle
          title={m.polls}
          note={last[0] ? fill(m.margin, { value: f.number(last[0].margin, 1) }) : undefined}
        />
        {#if last.length}
          <Table
            label={m.polls}
            rows={last}
            id={(row) => `${row.day} ${row.institute}`}
            rowHeight={44}
            columns={[
              {
                key: "institute",
                label: m.institute,
                width: 36,
                text: (row) => told(race.rules?.institutes[row.institute]),
              },
              ...shown.slice(0, 2).map((_, at) => ({
                key: `p${at}`,
                label: names[at]!,
                width: 16,
                align: "right" as const,
                text: (row: (typeof last)[number]) => f.percent(row.shares[at]!),
              })),
              {
                key: "bias",
                label: m.bias,
                width: 32,
                align: "right",
                text: (row) => biasOf(row.institute)[0],
                tone: (row) => biasOf(row.institute)[1],
              },
            ]}
          />
        {:else}<p class="t-base muted">{m.noPolls}</p>{/if}
      </Card>
      <Card>
        <CardTitle title={m.line} />
        {#if data.polls.length > 1}
          {const lines = $derived(pollLines(data.polls, shown.length))}
          {const marks = $derived(axis([0, ...lines.flat()]))}
          <LineChart
            label={m.line}
            series={lines.map((values, at) => ({ values, tone: candidateTone(shown, shown[at]!.at) }))}
            min={0}
            max={marks.max}
            ticks={marks.ticks}
            labels={[data.polls[0]!, data.polls.at(-1)!].map((poll) => f.monthShort(asDate(poll.day)))}
            format={(value) => f.percent(value)}
            height={210}
          />
          <Legend items={shown.map((one, at) => ({ label: names[at]!, tone: candidateTone(shown, one.at) }))} />
        {:else}
          <CardTitle title={m.turnout} small />
          <Bars
            tone="party-1"
            most={100}
            rows={data.turnout.map((one) => ({
              label: i18n.m.lists.groups[one.crowd]!,
              value: one.turnout,
              text: f.percent(one.turnout),
            }))}
          />
        {/if}
      </Card>
      {#if data.voter}
        {const one = $derived(data.voter)}
        {const choice = $derived(shown.find((other) => other.at === one.choice))}
        <Card>
          <CardTitle title={m.voter} note={m.simulated} />
          <PersonRow
            person={faceKey({ looks: one.looks, female: one.female, age: one.age, seed: voter })}
            name={first(one)}
            role={`${i18n.m.traits.professions[one.profession]![one.female ? 0 : 1]}, ${one.age}, ${game.name(one.town)}`}
            note={i18n.m.lists.groups[one.crowd]}
            size={60}
          />
          <KeyValues
            rows={[
              { label: m.earns, value: f.compact(one.income) },
              ...(choice ? [{ label: m.leans, value: choice.you ? i18n.m.votes.race.you : choice.person.name }] : []),
              { label: m.sure, value: f.percent(one.sure) },
              { label: m.weighs, value: m.reasons[one.why] },
              { label: m.wants, value: told(race.rules?.promises[one.promise]) },
            ]}
          />
          <Button onclick={() => (voter += 1)}>{m.next}</Button>
        </Card>
      {/if}
    </div>
  </Board>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .top {
    display: grid;
    grid-template-columns: minmax(0, 5fr) minmax(300px, 3fr);
    gap: var(--gap-cards);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--gap-cards);
  }

  @media (max-width: 1500px) {
    .top {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
