<script lang="ts">
  import Hemicycle from "../charts/Hemicycle.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { BillDetails, BillInfo } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { lawName, partyName, power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import type { Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import Figures from "../world/Figures.svelte";
  import { effectText, effectTone, leaning, leverName, parameterText } from "../world/power.ts";
  import { date, portrait } from "../world/text.ts";

  /** A law on the floor: how each party votes and why, and what can still change it (LEI-03, GOV-10). */
  let { number }: { number: number | null } = $props();
  const m = $derived(i18n.m.vote);
  const f = $derived(format());
  let bills = $state.raw<BillInfo[] | null>(null);
  let data = $state.raw<BillDetails | null>(null);
  const local = $derived((power.office?.bills ?? []).some((bill) => bill.number === number));
  const mine = $derived(
    power.office !== null && (local || (power.office.level === "nation" && power.office.country === game.subject)),
  );
  const chosen = $derived(
    bills?.find((bill) => bill.number === number)?.number ?? (local ? number : (bills?.[0]?.number ?? null)),
  );
  const followBills = follow<BillInfo[]>(
    (found) => (bills = found),
    () => (bills = []),
  );
  const followBill = follow<BillDetails>(
    (found) => (data = found),
    () => (data = null),
  );
  $effect(() => {
    void [game.day, power.changed];
    const country = game.subject;
    followBills(String(country), async () => [
      ...(power.office?.country === country ? (power.office?.bills ?? []) : []),
      ...(await ask("government", { country })).bills,
    ]);
  });
  $effect(() => {
    void [game.month, power.changed, bills];
    const [asked, country] = [chosen, local ? (power.office?.country ?? game.subject) : game.subject];
    if (asked === null) data = null;
    else followBill(`${asked} ${country}`, () => ask("bill", { number: asked, country }));
  });
  type Row = BillDetails["rows"][number];
  const kindOf = (bill: BillDetails) => power.rules?.kinds.find((kind) => kind.number === bill.kind);
  const situation = (row: Row): [string, Tone] => {
    const at = Math.min(4, Math.floor(leaning(row.count) / 20));
    return [m.states[at]!, (["critical", "critical", "warning", "positive", "positive"] as const)[at]!];
  };
  /** Who can still change the result: many seats, and not all of them decided. */
  const deciding = (bill: BillDetails) =>
    [...bill.rows]
      .filter((row) => row.leader && row.seats > 0)
      .sort((a, b) => b.count.open * 3 + b.count.no - a.count.open * 3 - a.count.no)
      .slice(0, 5);
  const waits = $derived(data?.stage === 8);
</script>

{#if bills === null}
  <div class="alone"><Loading lines={8} /></div>
{:else if chosen === null}
  <div class="alone"><EmptyState main title={m.none} text={m.noneText} icon="laws"><CountryPicker /></EmptyState></div>
{:else if data}
  {const bill = $derived(data)}
  {const law = $derived(power.law(bill.law))}
  <Board>
    <ScreenTitle
      title={lawName(bill.law)}
      sub={`${fill(m.sub, { kind: said(kindOf(bill)?.name), stage: i18n.m.stagesOfLaw[bill.stage]!.toLocaleLowerCase(), date: date(bill.due) })}${bill.needed ? `, ${m.house[bill.house]}` : ""}`}
    >
      <Figures>
        <Figure
          label={m.yes}
          value={f.number(bill.count.yes)}
          change={bill.count.yes >= bill.needed ? m.enough : fill(m.missing, { count: bill.needed - bill.count.yes })}
          changeTone={bill.count.yes >= bill.needed ? "positive" : "warning"}
        />
        <Figure label={m.open} value={f.number(bill.count.open)} />
        <Figure label={m.no} value={f.number(bill.count.no)} />
        <Figure label={m.needs} value={f.number(bill.needed)} />
      </Figures>
      {#if bills.length > 1}
        <Select
          label={m.choose}
          hideLabel
          options={bills.map((one) => ({ value: String(one.number), label: lawName(one.law) }))}
          value={String(chosen)}
          onchange={(id) => (location.hash = `/vote/${id}`)}
        />
      {/if}
      {#if mine && !waits}<Button href={`#/plenary/${bill.number}`}>{i18n.m.play.plenary.open}</Button>{/if}
      <CountryPicker />
    </ScreenTitle>
    <div class="floor">
      <Hemicycle
        label={fill(m.floor, { count: bill.members })}
        parts={[
          { value: bill.count.yes, tone: "positive", label: `${m.yes} ${bill.count.yes}` },
          { value: bill.count.open, tone: "undecided", label: `${m.open} ${bill.count.open}` },
          { value: bill.count.no, tone: "warning", label: `${m.no} ${bill.count.no}` },
        ]}
        rows={bill.members > 300 ? 13 : bill.members > 60 ? 7 : 3}
        seat={bill.members > 300 ? 8.2 : bill.members > 60 ? 12 : 20}
        inner={170}
        outer={456}
        title={f.number(bill.count.yes)}
        sub={m.today}
        big
      />
    </div>
    <div class="legend">
      <Legend
        items={[
          { label: `${m.yes} ${bill.count.yes}`, tone: "positive" },
          { label: `${m.open} ${bill.count.open}`, tone: "undecided" },
          { label: `${m.no} ${bill.count.no}`, tone: "warning" },
        ]}
      />
    </div>
    <div class="three">
      <Card>
        <CardTitle title={m.parties} small />
        <Table
          label={m.parties}
          rows={bill.rows.filter((row) => row.seats > 0)}
          id={(row: Row) => String(row.at)}
          rowHeight={30}
          columns={[
            { key: "name", label: m.party, width: 43, text: (row: Row) => partyName(row.kind) },
            {
              key: "yes",
              label: m.yes,
              width: 19,
              align: "right",
              text: (row: Row) => String(row.count.yes),
              sort: (row: Row) => row.count.yes,
            },
            {
              key: "open",
              label: m.open,
              width: 21,
              align: "right",
              text: (row: Row) => String(row.count.open),
              sort: (row: Row) => row.count.open,
            },
            {
              key: "no",
              label: m.no,
              width: 17,
              align: "right",
              text: (row: Row) => String(row.count.no),
              sort: (row: Row) => row.count.no,
            },
          ]}
        />
      </Card>
      <Card>
        <CardTitle title={m.why} note={m.whyNote} small />
        <Table
          label={m.why}
          rows={bill.rows.filter((row) => row.seats > 0)}
          id={(row: Row) => String(row.at)}
          rowHeight={30}
          columns={[
            { key: "name", label: m.party, width: 36, text: (row: Row) => partyName(row.kind) },
            ...m.reasons.map((label, at) => ({
              key: label,
              label,
              width: 16,
              align: "right" as const,
              text: (row: Row) => f.signed(row.why[at]!, 0),
              sort: (row: Row) => row.why[at]!,
              tone: (row: Row): Tone => (row.why[at]! > 4 ? "positive" : row.why[at]! < -4 ? "critical" : "muted"),
            })),
          ]}
        />
      </Card>
      <Card>
        <CardTitle title={m.text} note={bill.amended ? m.amended : undefined} small />
        <KeyValues
          rows={(law?.parameters ?? []).map((parameter, at) => ({
            label: said(parameter.name),
            value: fill(m.was, {
              before: parameterText(parameter, bill.before[at]!),
              value: parameterText(parameter, bill.values[at]!),
            }),
          }))}
        />
        <KeyValues
          rows={bill.effects.slice(0, 5).map((effect) => ({
            label: leverName(effect.lever),
            value: effectText(effect),
            tone: effectTone(effect),
          }))}
        />
      </Card>
    </div>
  </Board>
  <Panel width={400} label={m.who}>
    <CardTitle title={m.who} />
    <Rows items={deciding(bill)} padding={12}>
      {#snippet row(one)}
        {const [word, shade] = $derived(situation(one))}
        <div class="leader">
          <PersonRow
            person={portrait(one.leader!)}
            name={one.leader!.name}
            role={partyName(one.kind)}
            note={f.plural(i18n.m.cabinet.seats, one.seats)}
            state={word}
            tone={shade}
            size={52}
          />
          {#if mine && !waits && power.can("persuade")}
            <div class="two">
              <Button
                size="small"
                full
                busy={power.busy}
                onclick={() => power.act({ do: "persuade", bill: bill.number, party: one.at }, m.talked)}
              >
                {m.talk}
              </Button>
              {#if power.can("offer")}
                <Button
                  variant="soft"
                  size="small"
                  full
                  busy={power.busy}
                  onclick={() => power.act({ do: "offer", bill: bill.number, party: one.at }, m.given)}
                >
                  {m.give}
                </Button>
              {/if}
            </div>
          {/if}
        </div>
      {/snippet}
    </Rows>
    <CardTitle title={m.if} small />
    <KeyValues
      height={36}
      rows={[
        {
          label: bill.cost > 0 ? i18n.m.laws.cost : i18n.m.laws.saves,
          value: f.compact(Math.abs(bill.cost)),
          tone: bill.cost > 0 ? "critical" : "positive",
        },
        {
          label: i18n.m.month.popularity,
          value: fill(i18n.m.laws.points, { value: f.signed(bill.mood * 0.15) }),
          tone: bill.mood >= 0 ? "positive" : "critical",
        },
      ]}
    />
    {#if mine}
      <p class="t-detail muted">{fill(i18n.m.power.capitalOf, { value: f.number(power.office!.capital) })}</p>
      {#if waits && power.can("sanction")}
        <div class="two">
          <Button full busy={power.busy} onclick={() => power.act({ do: "veto", bill: bill.number }, m.vetoed)}>
            {m.veto}
          </Button>
          <Button
            variant="primary"
            full
            busy={power.busy}
            onclick={() => power.act({ do: "sign", bill: bill.number }, m.signed)}
          >
            {m.sign}
          </Button>
        </div>
      {:else if power.can("callVote")}
        <div class="two">
          <Button full busy={power.busy} onclick={() => power.act({ do: "postpone", bill: bill.number }, m.postponed)}>
            {m.postpone}
          </Button>
          <Button
            variant="primary"
            full
            busy={power.busy}
            onclick={() => power.act({ do: "callVote", bill: bill.number }, m.called)}
          >
            {m.callNow}
          </Button>
        </div>
      {:else if power.can("vote")}
        <div class="two">
          <Button
            full
            busy={power.busy}
            onclick={() => power.act({ do: "vote", bill: bill.number, yes: false }, m.voted)}
          >
            {m.mineNo}
          </Button>
          <Button
            variant="primary"
            full
            busy={power.busy}
            onclick={() => power.act({ do: "vote", bill: bill.number, yes: true }, m.voted)}
          >
            {m.mine}
          </Button>
        </div>
      {/if}
      {#if bill.author.you}
        <Button full busy={power.busy} onclick={() => power.act({ do: "withdraw", bill: bill.number }, m.withdrawn)}>
          {m.withdraw}
        </Button>
      {/if}
    {/if}
  </Panel>
{:else}
  <div class="alone"><Loading lines={8} /></div>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .floor {
    flex: 0 1 450px;
    min-height: 200px;
    display: flex;
    justify-content: center;
  }

  .floor :global([role="img"]) {
    height: 100%;
    max-height: 450px;
    aspect-ratio: 932 / 476;
    max-width: 100%;
  }

  .legend {
    display: flex;
    justify-content: center;
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(330px, 1fr));
    gap: var(--gap-cards);
    flex: 1 1 auto;
  }

  .leader {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .two {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-8);
  }
</style>
