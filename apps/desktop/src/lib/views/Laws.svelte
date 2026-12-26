<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { GovernmentDetails, LawRule, PreviewDetails } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { lawName, power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Steps from "../ui/Steps.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { axis, digits } from "../world/economy.ts";
  import { effectText, effectTone, leverName, parameterText } from "../world/power.ts";
  import { date, people, portrait } from "../world/text.ts";

  /** The number of the law that the address asks for. */
  let { law: asked }: { law: number | null } = $props();

  /** The laws of a country and what would happen if one of them changed (LEI-01, LEI-02, LEI-04, LEI-05, LEI-12). */
  const m = $derived(i18n.m.laws);
  const f = $derived(format());
  const icons = [
    ...["economy", "education", "health", "safety", "character", "environment"],
    ...["infrastructure", "energy", "justice", "social", "trade", "defense"],
  ];
  let area = $state(4);
  let number = $state(40);
  let kind = $state<number | null>(null);
  /** The values the player is trying. Nothing is decided until they are sent. */
  let trying = $state<number[] | null>(null);
  let preview = $state.raw<{ key: string; answer: PreviewDetails } | null>(null);

  const national = $derived((power.rules?.laws ?? []).filter((law) => law.level === "nation"));
  const law = $derived<LawRule | undefined>(national.find((one) => one.number === number));
  $effect(() => {
    const found = power.rules?.laws.find((one) => one.number === asked && one.level === "nation");
    if (found) [area, number, trying, kind] = [found.area, found.number, null, null];
  });
  const kindNow = $derived(kind !== null && law?.kinds.includes(kind) ? kind : (law?.kinds[0] ?? 3));
  const kindRule = $derived(power.rules?.kinds.find((one) => one.number === kindNow));
  const mine = $derived(power.office?.level === "nation" && power.office.country === game.subject);
  const may = $derived(
    mine && power.can(kindRule?.houses === 0 ? "decree" : "propose") && kindRule?.by.includes(power.office!.office),
  );
  function today(data: GovernmentDetails, one: LawRule): number[] {
    return (
      data.laws.find((line) => line.law === one.number)?.values ?? one.parameters.map((parameter) => parameter.start)
    );
  }
  const followPreview = follow<{ key: string; answer: PreviewDetails }>((found) => (preview = found));
  let shown = $state.raw<number[]>([]);
  $effect(() => {
    void [game.month, power.changed];
    const values = trying ?? shown;
    if (!law || values.length !== law.parameters.length) return;
    const question = { law: law.number, kind: kindNow, values, country: game.subject };
    const key = JSON.stringify(question);
    followPreview(String(game.subject), async () => ({ key, answer: await ask("preview", question) }));
  });
  function open(one: LawRule) {
    [number, trying, kind] = [one.number, null, null];
  }
  const reaction = (mood: number): number =>
    mood > 1.2 ? 0 : mood > 0.15 ? 1 : mood > -0.15 ? 2 : mood > -1.2 ? 3 : 4;
  const shades: Tone[] = ["positive", "positive", "muted", "critical", "critical"];
  const sure = (margin: number): [string, Tone] =>
    margin < 32
      ? [m.confidence[0]!, "positive"]
      : margin < 58
        ? [m.confidence[1]!, "warning"]
        : [m.confidence[2]!, "critical"];
  type Group = PreviewDetails["groups"][number];
  async function send() {
    const act = { do: "propose" as const, law: number, kind: kindNow, values: trying ?? shown };
    if (await power.act(act, kindRule?.houses === 0 ? m.signed : m.sent)) trying = null;
  }
</script>

<CountryView question="government">
  {#snippet children(data)}
    {const now = $derived(law ? today(data, law) : [])}
    {const values = $derived(trying ?? now)}
    {const moved = $derived(values.some((value, at) => value !== now[at]))}
    {const waiting = $derived(data.bills.find((bill) => bill.law === number))}
    {const line = $derived(data.laws.find((one) => one.law === number))}
    {const seen = $derived(preview?.answer)}
    {const justice = $derived(data.ministries.find((post) => post.body === 3))}
    <div class="screen" {@attach () => void (shown = now)}>
      <Panel edge="right" width={300} label={m.title}>
        <CardTitle title={m.title} note={String(national.length)} />
        <div class="topics">
          {#each power.rules?.areas ?? [] as one, at (one.id)}
            <button type="button" class="t-row" aria-pressed={at === area} onclick={() => (area = at)}>
              <Icon name={icons[at]!} size={20} current={at === area} /><span class="name">{said(one.name)}</span>
              <span class="t-caption muted">{national.filter((law) => law.area === at).length}</span>
            </button>
            {#if at === area}
              <div class="inside">
                {#each national.filter((law) => law.area === at) as one (one.number)}
                  <button type="button" class="t-base" aria-pressed={one.number === number} onclick={() => open(one)}>
                    {said(one.name)}
                  </button>
                {/each}
              </div>
            {/if}
          {/each}
        </div>
        <div class="stack push">
          <span class="t-caption muted">{m.type}</span>
          <Chips
            label={m.type}
            value={String(kindNow)}
            onchange={(value) => (kind = Number(value))}
            options={(law?.kinds ?? []).map((one) => ({
              value: String(one),
              label: said(power.rules?.kinds.find((rule) => rule.number === one)?.name),
            }))}
          />
          <p class="t-caption muted">{said(kindRule?.note)}</p>
        </div>
      </Panel>
      {#if law}
        <Board>
          <ScreenTitle
            title={said(law.name)}
            sub={fill(seen?.votes[1] ? m.needsBoth : seen?.votes[0] ? m.needs : m.noVote, {
              area: said(power.rules?.areas[law.area]?.name),
              kind: said(kindRule?.name).toLocaleLowerCase(),
              lower: seen?.votes[0]?.needed ?? 0,
              upper: seen?.votes[1]?.needed ?? 0,
            })}
          >
            {#if line?.until}<Tag text={fill(m.until, { date: date(line.until) })} tone="warning" />{/if}
            <CountryPicker />
          </ScreenTitle>
          <div class="pair">
            <Card>
              <CardTitle
                title={m.changes}
                note={line ? fill(m.in_force, { date: date(line.since) }) : undefined}
                small
              />
              {#each law.parameters as parameter, at (parameter.id)}
                <Slider
                  label={said(parameter.name)}
                  value={values[at] ?? parameter.start}
                  min={parameter.least}
                  max={parameter.most}
                  step={parameter.step}
                  text={values[at] === now[at]
                    ? parameterText(parameter, values[at] ?? parameter.start)
                    : `${parameterText(parameter, values[at]!)}, ${fill(m.today, { value: parameterText(parameter, now[at]!) })}`}
                  oninput={(value) => (trying = values.map((old, index) => (index === at ? value : old)))}
                />
              {/each}
              {#if !moved}<p class="t-detail muted">{m.nothing}</p>{/if}
              <div class="row">
                <Button disabled={!moved} onclick={() => (trying = null)}>{m.reset}</Button>
                <Button
                  disabled={values.every((value, at) => value === law.parameters[at]!.start)}
                  onclick={() => (trying = law.parameters.map((parameter) => parameter.start))}
                >
                  {m.revoke}
                </Button>
              </div>
            </Card>
            <Card>
              <CardTitle title={m.impact} small>
                {#if seen}<Tag text={sure(seen.margin)[0]} tone={sure(seen.margin)[1]} />{/if}
              </CardTitle>
              {#if seen}
                {const marks = $derived(axis([...seen.with, ...seen.without]))}
                <div class="figures">
                  <Figure
                    label={seen.cost >= 0 ? m.cost : m.saves}
                    value={f.compact(Math.abs(seen.cost))}
                    valueTone={seen.cost > 0 ? "critical" : seen.cost < 0 ? "positive" : undefined}
                  />
                  {#each seen.effects.slice(0, 3) as effect (effect.lever)}
                    <Figure
                      label={leverName(effect.lever)}
                      value={effectText(effect)}
                      valueTone={effectTone(effect)}
                      size="small"
                    />
                  {/each}
                </div>
                <LineChart
                  label={`${m.with}: ${f.percent(seen.with.at(-1)!)}. ${m.without}: ${f.percent(seen.without.at(-1)!)}`}
                  height={164}
                  min={marks.min}
                  max={marks.max}
                  ticks={marks.ticks}
                  labels={[i18n.m.time.today, m.half, m.in]}
                  format={(value) => f.percent(value, digits(marks.ticks))}
                  series={[
                    { values: seen.without, tone: "muted" },
                    { values: seen.with, tone: "positive" },
                  ]}
                />
                <Legend
                  items={[
                    { label: m.with, tone: "positive" },
                    { label: m.without, tone: "muted" },
                  ]}
                />
              {/if}
            </Card>
          </div>
          <div class="pair wide">
            <Card>
              <CardTitle title={m.winners} small />
              <Table
                label={m.winners}
                rows={seen?.groups.filter((group) => group.people > 0) ?? []}
                id={(row: Group) => String(row.group)}
                rowHeight={31}
                columns={[
                  { key: "name", label: m.group, width: 34, text: (row: Group) => i18n.m.lists.groups[row.group]! },
                  {
                    key: "effect",
                    label: m.effect,
                    width: 24,
                    align: "right",
                    text: (row: Group) => f.signed(row.mood),
                    sort: (row: Group) => row.mood,
                  },
                  {
                    key: "size",
                    label: m.size,
                    width: 18,
                    align: "right",
                    text: (row: Group) => people(row.people),
                    sort: (row: Group) => row.people,
                  },
                  {
                    key: "reaction",
                    label: m.reaction,
                    width: 24,
                    align: "right",
                    text: (row: Group) => m.reactions[reaction(row.mood)]!,
                    tone: (row: Group) => shades[reaction(row.mood)],
                  },
                ]}
              />
            </Card>
            <Card>
              <CardTitle title={m.legal} small />
              {#if justice}
                <PersonRow
                  person={portrait(justice.minister)}
                  name={justice.minister.name}
                  role={said(power.rules?.bodies.find((body) => body.number === 3)?.name)}
                  note={fill(m.risk, { value: seen?.risk ?? law.risk })}
                />
              {/if}
              <ItemRow
                title={mine && !may ? m.legalNo : m.legalYes}
                text={said(kindRule?.note)}
                tone={mine && !may ? "critical" : "positive"}
              />
              <KeyValues
                rows={[
                  { label: m.delay, value: fill(m.delayIs, { count: law.delay }) },
                  ...(seen?.effects.slice(3) ?? []).map((effect) => ({
                    label: leverName(effect.lever),
                    value: effectText(effect),
                    tone: effectTone(effect),
                  })),
                ]}
              />
            </Card>
          </div>
          <Card>
            <CardTitle title={m.process} note={seen ? fill(m.processNote, { days: seen.days }) : undefined} small />
            <Steps label={m.process} current={waiting ? waiting.stage : moved ? 1 : 0} steps={i18n.m.stagesOfLaw} />
          </Card>
          <footer>
            <strong class="t-lead">
              {#if waiting}{m.waiting}{:else if seen?.votes[0]}
                {fill(m.votes, { ...seen.votes[0].count })}
              {:else}{m.noVotes}{/if}
            </strong>
            {#if waiting}
              <Button variant="primary" href="#/vote/{waiting.number}">{m.follow}</Button>
            {:else if may}
              <span class="t-detail muted">
                {fill(i18n.m.power.capitalOf, { value: f.number(power.office!.capital) })}
              </span>
              <Button variant="primary" disabled={!moved} busy={power.busy} onclick={send}>
                {kindRule?.houses === 0 ? m.sign : m.send}
              </Button>
            {/if}
          </footer>
          {#if data.laws.length}
            <Card>
              <CardTitle title={m.history} note={f.plural(m.changed, data.laws.length)} small />
              <Table
                label={m.history}
                rows={data.laws.slice(0, 12)}
                id={(row) => String(row.law)}
                onopen={(row) => {
                  const one = power.law(row.law);
                  if (one) (open(one), (area = one.area));
                }}
                columns={[
                  { key: "law", label: i18n.m.cabinet.bill, width: 40, text: (row) => lawName(row.law) },
                  {
                    key: "kind",
                    label: m.type,
                    width: 25,
                    text: (row) => said(power.rules?.kinds.find((rule) => rule.number === row.kind)?.name),
                  },
                  {
                    key: "since",
                    label: i18n.m.decisions.date,
                    width: 20,
                    align: "right",
                    text: (row) => date(row.since),
                    sort: (row) => row.since,
                  },
                  {
                    key: "felt",
                    label: i18n.m.works.progress,
                    width: 15,
                    align: "right",
                    text: (row) => f.percent(row.felt),
                  },
                ]}
              />
            </Card>
          {/if}
        </Board>
      {/if}
    </div>
  {/snippet}
</CountryView>

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .topics {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .topics button {
    min-height: var(--control);
    border: 0;
    border-radius: var(--radius-tile);
    padding: var(--space-4) var(--space-12);
    display: flex;
    align-items: center;
    gap: var(--space-12);
    background: transparent;
    font-weight: 400;
    text-align: left;
  }

  .topics button:hover,
  .topics button[aria-pressed="true"] {
    background: var(--raised);
  }

  .topics button[aria-pressed="true"] {
    font-weight: 600;
  }

  .inside {
    display: flex;
    flex-direction: column;
    padding-left: var(--space-32);
  }

  .name {
    flex: 1;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .push {
    margin-top: auto;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(380px, 1fr));
    gap: var(--gap-cards);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-14);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
    margin-top: auto;
  }

  footer {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-12);
  }

  footer strong {
    margin-right: auto;
  }
</style>
