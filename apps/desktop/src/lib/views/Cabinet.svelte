<script lang="ts">
  import Hemicycle from "../charts/Hemicycle.svelte";
  import type { GovernmentDetails, MinistryInfo, PartyInfo } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { bodyName, lawName, partyName, power, said } from "../stores/power.svelte.ts";
  import Bar from "../ui/Bar.svelte";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import DecisionCard from "../ui/DecisionCard.svelte";
  import Figure from "../ui/Figure.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import PortraitCard from "../ui/PortraitCard.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import Figures from "../world/Figures.svelte";
  import { markTone, partyTone, seatsOf } from "../world/power.ts";
  import { ago, date, portrait } from "../world/text.ts";

  /** Who governs with the head of a country, how safe the majority is and what is on its way (GOV-02, GOV-03, GOV-06). */
  const m = $derived(i18n.m.cabinet);
  const f = $derived(format());
  const mood = (post: MinistryInfo): [string, Tone] =>
    post.loyalty < 35
      ? [m.couldBreak, "critical"]
      : post.record < 42
        ? [m.weak, "warning"]
        : post.record > 64
          ? [m.works, "positive"]
          : [m.steady, "muted"];
  const party = (data: GovernmentDetails, at: number | null) =>
    at === null ? m.noParty : partyName(data.parties[at]?.kind ?? null);
  /** The leaders whose votes matter the most: large parties that are not safe. */
  const leaders = (data: GovernmentDetails) =>
    [...data.parties]
      .filter((one) => one.leader && !one.head && one.seats[0] > 0)
      .sort((a, b) => b.seats[0] * (100 - Math.abs(b.bond - 50)) - a.seats[0] * (100 - Math.abs(a.bond - 50)))
      .slice(0, 4);
  const bond = (one: PartyInfo): [string, Tone] =>
    one.bond > 65 ? [m.bondClose, "positive"] : one.bond > 40 ? [m.bondOpen, "warning"] : [m.bondFar, "critical"];
</script>

<CountryView question="government">
  {#snippet children(data)}
    {const lower = $derived(data.members[0])}
    <div class="screen">
      <Board>
        <ScreenTitle
          title={data.mine ? m.title : fill(m.of, { place: game.name(data.place) })}
          sub={data.mine
            ? undefined
            : fill(i18n.m.power.onlyLook, { name: data.head?.person.name ?? i18n.m.power.noOne })}
        >
          <Figures>
            <Figure label={m.governability} value={f.number(data.governability)} />
            <Figure
              label={m.base}
              value={f.number(data.inside[0])}
              change={fill(m.ofMembers, { count: f.number(lower) })}
              valueTone={data.inside[0] * 2 > lower ? undefined : "critical"}
            />
            <Figure label={m.cohesion} value={f.percent(data.cohesion)} />
            <Figure label={m.executed} value={f.percent(data.yearDone)} />
          </Figures>
          <CountryPicker />
        </ScreenTitle>
        <ul class="people">
          {#each data.ministries as post (post.body)}
            {const [word, shade] = $derived(mood(post))}
            <li>
              <a href="#/ministries/{post.body}" class={{ danger: shade === "critical" }}>
                <PortraitCard
                  person={portrait(post.minister)}
                  name={post.minister.name}
                  role={bodyName(post.body)}
                  height={150}
                >
                  <span class="t-caption muted">{party(data, post.party)}</span>
                  <span class="marks">
                    <span class="t-caption muted">{m.skill} <b class="numbers">{post.skill}</b></span>
                    <span class="t-caption muted">{m.loyalty} <b class="numbers">{post.loyalty}</b></span>
                    <Bar value={post.skill} tone={markTone(post.skill)} />
                    <Bar value={post.loyalty} tone={markTone(post.loyalty)} />
                  </span>
                  <span class="t-caption" style:color={tone(shade)}>{word}</span>
                  {#if data.mine && post.why}
                    <span class="t-caption" style:color={tone(post.why.weight < 0 ? "critical" : "muted")}>
                      {fill(i18n.m.lives.cabinet.remembers, { why: i18n.m.lives.known.whys[post.why.why] ?? "" })}
                    </span>
                  {/if}
                </PortraitCard>
              </a>
            </li>
          {/each}
        </ul>
        <section>
          <CardTitle title={m.bills}>
            {#if data.mine}<Button icon="laws" href="#/laws">{m.propose}</Button>{/if}
          </CardTitle>
          {#if data.bills.length}
            <table>
              <thead class="t-caption muted">
                <tr>
                  <th scope="col">{m.bill}</th><th scope="col">{m.stage}</th>
                  <th scope="col" class="wide">{m.process}</th><th scope="col" class="right">{m.votes}</th>
                  <th scope="col" class="right">{m.due}</th>
                </tr>
              </thead>
              <tbody>
                {#each data.bills as bill (bill.number)}
                  <tr class="t-row">
                    <th scope="row"><a href="#/vote/{bill.number}">{lawName(bill.law)}</a></th>
                    <td>{i18n.m.stagesOfLaw[bill.stage]}</td>
                    <td class="wide">
                      <span class="steps" aria-hidden="true">
                        {#each i18n.m.stagesOfLaw as name, at (name)}
                          <i class={{ done: at < bill.stage, now: at === bill.stage }}></i>
                        {/each}
                      </span>
                    </td>
                    <td
                      class="right numbers"
                      style:color={tone(bill.needed === 0 || bill.count.yes >= bill.needed ? "positive" : "warning")}
                    >
                      {bill.needed ? fill(m.votesOf, { yes: bill.count.yes, needed: bill.needed }) : m.noVote}
                    </td>
                    <td class="right numbers">{date(bill.due)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {:else}<p class="t-detail muted">{m.noBills}</p>{/if}
        </section>
      </Board>
      <Panel width={470} label={m.lower}>
        <CardTitle
          title={m.lower}
          note={fill(m.majorities, { simple: Math.floor(lower / 2) + 1, amendment: Math.ceil(lower * 0.6) })}
        />
        <Hemicycle
          label={fill(i18n.m.vote.floor, { count: lower })}
          parts={seatsOf(data.parties, 0)}
          rows={lower > 200 ? 11 : 6}
          seat={lower > 200 ? 4.6 : 7}
          title={f.number(data.inside[0])}
          sub={m.withYou}
        />
        <Legend
          items={data.parties
            .filter((one) => one.seats[0] > 0)
            .slice(0, 12)
            .map((one) => ({ label: `${partyName(one.kind)} ${one.seats[0]}`, tone: partyTone(one) }))}
        />
        {#if data.members[1]}
          <div class="senate">
            <Hemicycle
              label={fill(i18n.m.vote.floor, { count: data.members[1] })}
              parts={seatsOf(data.parties, 1)}
              rows={5}
              seat={6}
              inner={70}
              outer={180}
            />
            <div>
              <strong class="t-row">{m.upper}</strong>
              <p class="t-detail body">
                {fill(m.senate, { inside: data.inside[1], others: data.members[1] - data.inside[1] })}
              </p>
            </div>
          </div>
        {/if}
        <CardTitle title={data.mine ? m.convince : m.leaders} small />
        <Rows items={leaders(data)} padding={8}>
          {#snippet row(one)}
            {const [word, shade] = $derived(bond(one))}
            <div class="leader">
              <PersonRow
                person={portrait(one.leader!)}
                name={one.leader!.name}
                role={fill(m.leads, { party: partyName(one.kind) })}
                note={f.plural(m.seats, one.seats[0])}
                state={word}
                tone={shade}
              />
              {#if data.mine && power.can("offer")}
                {#if one.inside}
                  <Button
                    size="small"
                    busy={power.busy}
                    onclick={() => power.act({ do: "expel", party: one.at }, m.expelled)}
                  >
                    {m.expel}
                  </Button>
                {:else}
                  <Button
                    size="small"
                    busy={power.busy}
                    onclick={() => power.act({ do: "invite", party: one.at }, m.invited)}
                  >
                    {m.invite}
                  </Button>
                {/if}
              {/if}
            </div>
          {/snippet}
        </Rows>
        {#if data.leak}
          <DecisionCard
            title={i18n.m.lives.cabinet.leak}
            text={`${i18n.m.lives.cabinet.leakText} ${ago(data.leak.day)}`}
          >
            {#snippet actions()}<Button href="#/news/{data.leak!.event}">{i18n.m.news.why}</Button>{/snippet}
          </DecisionCard>
        {/if}
        {#if data.crisis && data.mine}
          <DecisionCard
            title={said(power.rules?.crises.find((one) => one.number === data.crisis!.kind)?.name)}
            text={`${m.crisis}, ${ago(data.crisis.since)}`}
          >
            {#snippet actions()}<Button variant="primary" href="#/crisis">{m.decide}</Button>{/snippet}
          </DecisionCard>
        {/if}
      </Panel>
    </div>
  {/snippet}
</CountryView>

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .people {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
    gap: var(--space-10);
  }

  .people a {
    display: block;
    height: 100%;
    color: inherit;
    text-decoration: none;
    border-radius: var(--radius-card);
    outline-offset: 2px;
  }

  .people a:hover {
    background: var(--raised);
  }

  .danger {
    box-shadow: 0 0 0 1px var(--critical);
  }

  .marks {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-4) var(--space-8);
  }

  .marks b {
    color: var(--ink);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th {
    font-weight: 400;
    text-align: left;
  }

  tbody th {
    font-weight: 600;
  }

  tbody a {
    color: inherit;
    text-decoration: none;
  }

  tbody a:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  tbody tr > * {
    border-top: 1px solid var(--line);
    padding: var(--space-8) var(--space-10) var(--space-8) 0;
  }

  .right {
    text-align: right;
  }

  .steps {
    display: flex;
    gap: var(--space-3);
  }

  .steps i {
    width: 12px;
    height: 8px;
    border-radius: var(--radius-pill);
    background: var(--raised);
  }

  .steps .done {
    background: var(--positive);
  }

  .steps .now {
    background: var(--you);
  }

  .senate {
    display: grid;
    grid-template-columns: 190px 1fr;
    align-items: center;
    gap: var(--space-16);
  }

  .leader {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  @media (max-width: 1500px) {
    .wide {
      display: none;
    }
  }
</style>
