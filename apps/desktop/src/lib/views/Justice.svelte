<script lang="ts">
  import { likely } from "../world/likely.svelte.ts";
  import Hemicycle from "../charts/Hemicycle.svelte";
  import type { CaseInfo, JusticeDetails } from "../engine/institutions.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import { lawName, power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Legend from "../ui/Legend.svelte";
  import Meter from "../ui/Meter.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import SegmentedBar from "../ui/SegmentedBar.svelte";
  import Select from "../ui/Select.svelte";
  import Steps from "../ui/Steps.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { companyName } from "../world/economy.ts";
  import Figures from "../world/Figures.svelte";
  import { dangerTones, practiceName, roleOf, told, watcherName } from "../world/institutions.ts";
  import { markTone } from "../world/power.ts";
  import { date, portrait } from "../world/text.ts";

  /** Investigations, the highest court, a parliament that may end a government, and how the bodies of justice are (LEI-06 to LEI-15). */
  const m = $derived(i18n.m.institutions.justice);
  const f = $derived(format());
  let chosen = $state<number | null>(null);
  let wanted = $state("");
  const outcomes: Tone[] = ["critical", "muted", "positive", "critical"];
  const strong = (strength: number): 0 | 1 | 2 => (strength > 58 ? 2 : strength > 32 ? 1 : 0);
  /** From who lets governments go on to who stops them, as the seats of a room. */
  function seats(judges: readonly number[]) {
    const [friends, others] = [judges.filter((one) => one > 25), judges.filter((one) => one < -25)];
    const parts: { value: number; tone: Tone; label: string }[] = [
      { value: friends.length, tone: "positive", label: m.leans[0]! },
      { value: judges.length - friends.length - others.length, tone: "undecided", label: m.leans[1]! },
      { value: others.length, tone: "warning", label: m.leans[2]! },
    ];
    return parts;
  }
  const lean = (value: number) => m.leans[value > 25 ? 0 : value < -25 ? 2 : 1]!;
  const accused = (one: CaseInfo) => m.accused[one.stage > 2 ? 2 : one.stage > 0 ? 1 : 0]!;
  const answer = (one: CaseInfo, watch: "cooperate" | "defend" | "hush", done: string) =>
    institutions.do({ watch, case: one.number }, done);
  const post = (one: CaseInfo) => power.office?.governs && one.rank === 1 && one.body !== null;
  const lower = (data: JusticeDetails) => data.impeachment.houses[0];
</script>

<CountryView question="justice">
  {#snippet children(data)}
    {const one = $derived(data.cases.find((other) => other.number === chosen) ?? data.cases[0])}
    {const others = $derived(data.cases.filter((other) => other.number !== one?.number))}
    <Board>
      <ScreenTitle title={data.mine ? m.title : fill(m.of, { place: game.name(data.place) })} sub={m.sub}>
        <Figures>
          <Figure
            label={m.risk}
            value={f.percent(data.risk)}
            valueTone={data.risk > 50 ? "critical" : data.risk > 20 ? "warning" : undefined}
          />
          <Figure label={m.against} value={f.number(data.against)} />
          <Figure label={m.inquiries} value={f.number(data.inquiries.length)} />
          <Figure label={m.trust} value={f.percent(data.trust)} />
        </Figures>
        <CountryPicker />
      </ScreenTitle>
      <div class="top">
        <Card>
          {#if one}
            <CardTitle title={practiceName(one.practice)}>
              <Tag text={m.open[one.outcome]!} tone={outcomes[one.outcome]} />
            </CardTitle>
            <p class="t-base body">
              {fill(m.about, {
                practice: practiceName(one.practice),
                amount: f.money(one.amount, data.coin),
                watcher: watcherName(one.by),
              })}
            </p>
            <Steps label={m.case} steps={m.stages} current={one.stage} />
            <div class="pair">
              <div>
                <CardTitle title={m.involved} small />
                <a href="#/person/{one.person.id}">
                  <PersonRow
                    person={portrait(one.person)}
                    name={one.person.name}
                    role={roleOf(one)}
                    state={accused(one)}
                    tone="critical"
                  />
                </a>
                {#if one.owner && one.company}
                  <a href="#/person/{one.owner.id}">
                    <PersonRow
                      person={portrait(one.owner)}
                      name={one.owner.name}
                      role={companyName(one.company)}
                      note={m.owner}
                      state={m.accused[one.stage > 2 ? 1 : 0]}
                      tone="warning"
                    />
                  </a>
                {/if}
              </div>
              <div>
                <CardTitle title={m.evidence} small />
                <Rows items={one.evidence.slice(-4)} padding={8}>
                  {#snippet row(proof)}
                    {const rule = $derived(institutions.rules?.evidence[proof.kind])}
                    <ItemRow
                      title={told(rule)}
                      text={fill(m.foundOn, { date: date(proof.day) })}
                      icon={rule?.icon}
                      tag={m.strong[strong(proof.strength)]}
                      tone={(["muted", "warning", "critical"] as const)[strong(proof.strength)]}
                    />
                  {/snippet}
                </Rows>
              </div>
            </div>
            <Figures>
              <Figure size="small" label={m.giveBack} value={f.money(one.fine, data.coin)} valueTone="critical" />
              <Figure
                size="small"
                label={m.years}
                value={fill(m.yearsOf, { least: one.years[0], most: one.years[1] })}
              />
              <Figure
                size="small"
                label={m.company}
                value={one.company ? companyName(one.company) : m.noCompany}
                valueTone={one.company ? "warning" : undefined}
              />
              {#if one.abroad !== null}<Figure
                  size="small"
                  label={m.abroad}
                  value={fill(m.chance, { value: likely(one.abroad) })}
                  valueTone="warning"
                />{/if}
            </Figures>
            <div class="actions">
              {#if data.mine && one.outcome === 0 && one.stance === 0}
                <Button
                  variant="primary"
                  busy={institutions.busy}
                  onclick={() => answer(one, "cooperate", m.cooperated)}
                >
                  {m.cooperate}
                </Button>
                {#if post(one)}
                  <Button busy={power.busy} onclick={() => power.act({ do: "dismiss", body: one.body! }, m.dismissed)}>
                    {fill(m.dismiss, { name: one.person.name.split(" ").at(-1)! })}
                  </Button>
                {/if}
                <Button busy={institutions.busy} onclick={() => answer(one, "defend", m.defended)}>{m.defend}</Button>
                <Button variant="danger" busy={institutions.busy} onclick={() => answer(one, "hush", m.hushed)}>
                  {m.hush}
                </Button>
                <span class="t-detail warn">{fill(m.hushRisk, { value: likely(data.hush) })}</span>
              {:else if one.stance}<span class="t-base muted">{m.stance[one.stance]}</span>{/if}
              <Button href="#/news/{one.event}">{m.chain}</Button>
            </div>
          {:else}<EmptyState title={m.noCase} text={m.noCaseText} icon="justice" />{/if}
        </Card>
        <Card>
          <CardTitle title={m.top} note={f.plural(m.judges, data.courts.judges.length)} />
          <Hemicycle label={m.top} parts={seats(data.courts.judges)} rows={2} seat={12} inner={92} outer={150} />
          <Legend items={seats(data.courts.judges)} />
          <PersonRow
            person={portrait(data.courts.chief)}
            name={data.courts.chief.name}
            role={m.chief}
            state={lean(data.courts.mood)}
          />
          {#if data.mine && data.courts.vacancy !== null}
            <CardTitle title={m.chair} small />
            <p class="t-detail muted">{fill(m.chairText, { date: date(data.courts.vacancy) })}</p>
            {#each data.courts.names as name, choice (name.person.id)}
              <div class="name">
                <PersonRow person={portrait(name.person)} name={name.person.name} role={lean(name.lean)} />
                <Button
                  size="small"
                  busy={institutions.busy}
                  onclick={() => institutions.do({ watch: "judge", choice }, m.named)}
                >
                  {i18n.m.institutions.agencies.name}
                </Button>
              </div>
            {/each}
          {/if}
          <Rows items={data.challenges.slice(0, 3)} padding={8}>
            {#snippet row(trial)}
              <ItemRow
                title={lawName(trial.law)}
                text={fill(m.trial, { date: date(trial.due) })}
                tag={fill(m.falls, { value: f.percent(trial.falls) })}
                tone={trial.falls > 55 ? "critical" : "warning"}
              />
            {/snippet}
          </Rows>
          <Rows items={data.rulings.slice(0, 3)} padding={8}>
            {#snippet row(ruling)}
              <a href="#/news/{ruling.event}">
                <ItemRow
                  title={lawName(ruling.law)}
                  text={fill(m.ruled, { date: date(ruling.day) })}
                  tag={ruling.kept ? m.kept : m.fell}
                  tone={ruling.kept ? "positive" : "critical"}
                />
              </a>
            {/snippet}
          </Rows>
          {#if !data.challenges.length && !data.rulings.length}<p class="t-base muted">{m.noTrial}</p>{/if}
          {#if data.contestable.length && game.home === data.place.id}
            {const law = $derived(data.contestable.find((line) => String(line.law) === wanted) ?? data.contestable[0]!)}
            <CardTitle title={m.contest} small />
            <p class="t-detail muted">{m.contestText}</p>
            <div class="name">
              <Select
                label={m.contest}
                hideLabel
                options={data.contestable.map((line) => ({ value: String(line.law), label: lawName(line.law) }))}
                value={String(law.law)}
                onchange={(value) => (wanted = value)}
              />
              <Button
                size="small"
                busy={institutions.busy}
                onclick={() => institutions.do({ watch: "contest", law: law.law }, m.contested)}
              >
                {fill(m.falls, { value: f.percent(law.falls) })}
              </Button>
            </div>
          {/if}
        </Card>
      </div>
      <div class="three">
        <Card>
          <CardTitle title={m.others} />
          {#if others.length}
            <Table
              label={m.others}
              rows={others.slice(0, 6)}
              id={(row) => String(row.number)}
              rowHeight={40}
              onopen={(row) => (chosen = row.number)}
              columns={[
                {
                  key: "case",
                  label: m.case,
                  width: 48,
                  text: (row) => `${practiceName(row.practice)}, ${row.person.name}`,
                },
                { key: "body", label: m.body, width: 32, text: (row) => watcherName(row.by) },
                {
                  key: "danger",
                  label: m.danger,
                  width: 20,
                  align: "right",
                  text: (row) => (row.outcome ? m.open[row.outcome]! : m.dangers[row.danger]!),
                  tone: (row) => (row.outcome ? outcomes[row.outcome] : dangerTones[row.danger]),
                },
              ]}
            />
          {:else}<p class="t-base muted">{m.noCase}</p>{/if}
          {#each data.jailed.slice(0, 3) as one (one.person.id)}
            <ItemRow title={one.person.name} text={`${m.jailed}, ${fill(m.until, { date: date(one.until) })}`} />
          {/each}
        </Card>
        <Card>
          {const house = $derived(lower(data))}
          <CardTitle title={m.impeachment} note={fill(m.needs, { count: f.number(house.needed) })} />
          <SegmentedBar
            label={m.impeachment}
            showLabels
            parts={[
              { value: house.votes[0], tone: "critical", label: fill(m.for, { count: f.number(house.votes[0]) }) },
              { value: house.votes[1], tone: "undecided", label: fill(m.doubt, { count: f.number(house.votes[1]) }) },
              {
                value: house.votes[2],
                tone: "positive",
                label: fill(data.mine ? m.withYou : m.with, { count: f.number(house.votes[2]) }),
              },
            ]}
          />
          {#if data.impeachment.asked}
            <p class="t-row">{f.plural(m.requests, data.impeachment.asked.requests)}</p>
            <p class="t-row warn">{fill(m.asked, { date: date(data.impeachment.asked.vote) })}</p>
          {:else}<p class="t-row">{m.notAsked}</p>{/if}
          {#if data.mine}
            <p class="t-detail muted">{m.buyText}</p>
            <div>
              <Button
                variant="danger"
                busy={institutions.busy}
                onclick={() => institutions.do({ watch: "buySupport" }, m.bought)}
              >
                {m.buy}
              </Button>
            </div>
          {/if}
        </Card>
        <Card>
          <CardTitle title={m.bodies} />
          <div class="grid">
            {#each [[m.independence, data.courts.independence, false], [m.speed, data.courts.speed, false], [m.crowding, data.courts.crowding, true], [m.defenders, data.courts.defenders, false], [m.rights, data.courts.rights, false], [m.press, data.press, false]] as const as [label, value, bad] (label)}
              <Meter
                {label}
                value={Math.min(100, value)}
                text={f.percent(value)}
                tone={bad ? (value > 100 ? "critical" : value > 85 ? "warning" : "positive") : markTone(value)}
              />
            {/each}
          </div>
          <p class="t-detail body">
            {fill(m.waiting, {
              votes: f.number(data.courts.waiting[0]),
              work: f.number(data.courts.waiting[1]),
              crime: f.number(data.courts.waiting[2]),
            })}
          </p>
        </Card>
      </div>
    </Board>
  {/snippet}
</CountryView>

<style>
  .top {
    display: grid;
    grid-template-columns: minmax(0, 6fr) minmax(0, 4fr);
    gap: var(--gap-cards);
  }

  .three,
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  .pair > div {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    min-width: 0;
  }

  a {
    display: block;
    color: inherit;
    text-decoration: none;
    border-radius: var(--radius-nav);
  }

  a:hover {
    background: var(--raised);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-12) var(--space-14);
  }

  .actions,
  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-10);
  }

  .actions {
    margin-top: auto;
  }

  .name {
    justify-content: space-between;
  }

  .warn {
    color: var(--warning);
  }
</style>
