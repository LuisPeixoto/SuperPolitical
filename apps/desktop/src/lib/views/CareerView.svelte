<script lang="ts">
  import { likely } from "../world/likely.svelte.ts";
  import { ask } from "../engine/client.ts";
  import type { LadderStep } from "../engine/elections.ts";
  import type { PostInfo, WorkDetails } from "../engine/lives.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { life } from "../stores/life.svelte.ts";
  import { lawName, power } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { levelTone, said } from "../world/affairs.ts";
  import Figures from "../world/Figures.svelte";
  import Bars from "../world/Bars.svelte";
  import PostingCard from "../world/PostingCard.svelte";
  import { employerOf, titleOf } from "../world/lives.ts";
  import { officeOf } from "../world/news.ts";
  import { date, portrait } from "../world/text.ts";

  /** The offices of a life, what each one asks for, and where the player is known (PER-06, PER-07). */
  const m = $derived(i18n.m.votes.career);
  const f = $derived(format());
  const data = $derived(race.career);
  let chosen = $state<number | null>(null);
  let leaving = $state(false);
  const w = $derived(i18n.m.lives.work);
  let work = $state.raw<WorkDetails | null>(null);
  let filter = $state("0");
  let hours = $state<number | null>(null);
  $effect(() => {
    void [game.month, power.changed];
    void ask("work", {})
      .then((found) => ([work, hours] = [found, null]))
      .catch(() => {});
  });
  const money = (value: number) => f.money(value, work?.coin ?? "USD");
  /** The state and its schools, companies, and what is abroad. */
  const sort = ({ employer }: PostInfo) => (employer < 2 ? "1" : employer === 4 ? "3" : "2");
  const shown = $derived(
    (work?.openings ?? []).filter((one) => filter === "0" || sort(one.post) === filter).slice(0, 8),
  );
  // The engine hears the hours when the hand stops.
  let later: ReturnType<typeof setTimeout> | undefined;
  function study(value: number) {
    hours = value;
    clearTimeout(later);
    later = setTimeout(() => void life.do({ life: "study", hours: value }), 400);
  }
  /** Offices and jobs together, the newest first. */
  const history = $derived.by(() => {
    if (!data) return [];
    const { female } = data.person;
    type Line = { at: number; title: string; text: string; icon: string; now: boolean; tone: Tone };
    const offices = data.held.map((held): Line => {
      const now = held.won && held.to === null;
      const span =
        held.to === null
          ? fill(m.from, { from: date(held.from) })
          : fill(m.fromTo, { from: year(held.from), to: year(held.to) });
      const votes = held.votes ? `, ${fill(m.withVotes, { votes: f.number(held.votes) })}` : "";
      return {
        at: held.from,
        title: `${officeOf(held.seat, true, female)}, ${game.name(held.place)}`,
        text: held.won ? span + votes : fill(m.lost, { votes: f.number(held.votes), date: date(held.from) }),
        icon: held.won ? "government" : "elections",
        now,
        tone: now ? "you" : held.won ? "positive" : "muted",
      };
    });
    const jobs = (work?.past ?? []).map((one): Line => ({
      at: one.from,
      title: titleOf(one.post.profession, one.post.level, female),
      text: `${employerOf(one.post)}, ${fill(w.fromTo, { from: year(one.from), to: year(one.to) })}, ${w.hows[one.how] ?? ""}`,
      icon: "business",
      now: false,
      tone: "muted",
    }));
    const job = work?.job;
    const now = job
      ? [
          {
            at: job.since,
            title: titleOf(job.post.profession, job.post.level, female),
            text: `${employerOf(job.post)}, ${fill(w.from, { date: date(job.since) })}`,
            icon: "business",
            now: true,
            tone: "you" as Tone,
          },
        ]
      : [];
    return [...now, ...offices, ...jobs].sort((a, b) => Number(b.now) - Number(a.now) || b.at - a.at);
  });
  const order = [7, 3, 6, 2, 4, 5, 0];
  const year = (day: number) => asDate(day).getUTCFullYear();
  const why = (one: LadderStep) =>
    one.now
      ? m.now
      : one.refused === null
        ? m.may
        : one.refused === "already"
          ? m.running
          : (i18n.m.power.refusals[one.refused as "noParty"] ?? "");
</script>

{#if !race.known}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data}
  <div class="alone"><EmptyState main title={m.title} text={i18n.m.power.refusals.noOffice} icon="character" /></div>
{:else}
  {const steps = $derived(order.map((seat) => data.ladder.find((one) => one.seat === seat)!))}
  {const one = $derived(
    steps.find((step) => step.seat === chosen) ?? steps.find((step) => step.refused === null) ?? steps[0]!,
  )}
  <Board>
    <ScreenTitle title={m.title} sub={m.sub}>
      <Figures>
        {#if work?.salary}<Figure label={w.salary} value={money(work.salary)} />{/if}
        <Figure label={m.savings} value={money(data.savings)} />
        {#if work}
          <Figure label={w.name} value={f.number(work.name)} />
          <Figure label={w.contacts} value={f.number(work.contacts)} />
        {/if}
        <Figure label={m.strength} value={f.number(data.strength)} />
        <Figure label={fill(m.known, { place: data.home.name })} value={f.number(data.town)} />
      </Figures>
    </ScreenTitle>
    <Card>
      <CardTitle title={m.offices} />
      <div class="offices">
        {#each steps as step (step.seat)}
          <button
            type="button"
            class={{ now: step.now, had: step.held?.won && !step.now }}
            aria-pressed={step.seat === one.seat}
            onclick={() => (chosen = step.seat)}
          >
            <strong class="t-row">{officeOf(step.seat, true, data.person.female)}</strong>
            <span class="t-caption">
              {step.now
                ? m.now
                : step.held?.won
                  ? fill(m.won, { year: year(step.held.from) })
                  : step.refused === null
                    ? m.may
                    : f.number(step.known) + " / " + f.number(step.asks)}
            </span>
          </button>
        {/each}
      </div>
      <div class="chosen">
        <div>
          <strong class="t-card-title-small">
            {officeOf(one.seat, true, data.person.female)}, {game.name(one.place)}
          </strong>
          <p class="t-base body">
            {one.vote === null ? "" : `${fill(m.votes, { date: date(one.vote) })}. `}{fill(m.asks, {
              value: f.number(one.asks),
              own: f.number(one.known),
            })}
            {fill(m.least, { value: one.least })}
          </p>
          <p class="t-detail muted">{why(one)}</p>
        </div>
        <Button
          variant="primary"
          disabled={one.refused !== null}
          busy={race.busy}
          onclick={async () => {
            if (await race.step({ do: "run", office: one.id }, m.running)) location.hash = "/campaign";
          }}
        >
          {m.run}
        </Button>
      </div>
    </Card>
    <PostingCard />
    {#if work && life.rules}
      <div class="two">
        <Card>
          <CardTitle title={w.openings}>
            <Chips
              label={w.openings}
              options={w.filters.map((text, at) => ({ value: String(at), text, label: text }))}
              value={filter}
              onchange={(value) => (filter = value)}
            />
          </CardTitle>
          {#if shown.length}
            <table>
              <thead class="t-caption muted">
                <tr>
                  <th scope="col">{w.opening}</th><th scope="col">{w.where}</th>
                  <th scope="col" class="right">{w.pay}</th><th scope="col" class="right">{w.chance}</th><td></td>
                </tr>
              </thead>
              <tbody>
                {#each shown as one (one.number)}
                  <tr class="t-row">
                    <th scope="row">
                      {titleOf(one.post.profession, one.post.level, data.person.female)}
                      {#if one.invited}<Tag text={w.invited} tone="you" />{/if}
                    </th>
                    <td>{employerOf(one.post)}</td>
                    <td class="right numbers">{money(one.post.pay)}</td>
                    <td class="right numbers" style:color={tone(levelTone(one.chance))}>{likely(one.chance)}</td>
                    <td class="right">
                      <Button
                        size="small"
                        busy={life.busy}
                        disabled={work.governs || work.interview !== null}
                        onclick={() => life.do({ life: "apply", opening: one.number }, w.applied)}
                      >
                        {w.apply}
                      </Button>
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {:else}<p class="t-base muted">{w.noOpenings}</p>{/if}
          {#if work.governs}<p class="t-base warn">{w.governs}</p>
          {:else if work.away !== null}<p class="t-base warn">{fill(w.away, { date: date(work.away) })}</p>{/if}
          <p class="t-detail muted">{w.change}</p>
        </Card>
        <Card>
          <CardTitle title={w.cv} />
          {#if history.length}
            <Rows items={history.slice(0, 7)} padding={8}>
              {#snippet row(one)}
                <ItemRow
                  title={one.title}
                  text={one.text}
                  icon={one.icon}
                  tag={one.now ? w.now : undefined}
                  tone={one.tone}
                />
              {/snippet}
            </Rows>
          {:else}<p class="t-base muted">{w.noCv}</p>{/if}
        </Card>
      </div>
      <div class="three">
        <Card>
          <CardTitle title={w.exam}>
            {#if work.exam}<Tag text={work.exam.entered ? w.entered : w.open} tone="positive" />{/if}
          </CardTitle>
          {#if work.exam}
            {const exam = $derived(life.rules.professions[work.exam.profession]!.exam)}
            <p class="t-base body">
              {fill(w.examText, {
                exam: i18n.language === "pt-BR" ? exam.pt : exam.en,
                places: f.number(work.exam.places),
                people: f.number(work.exam.people),
                date: date(work.exam.day),
              })}
            </p>
          {/if}
          <Meter label={w.ready} value={work.ready} text={f.percent(work.ready)} tone={levelTone(work.ready)} />
          <Slider
            label={w.hours}
            value={hours ?? work.hours}
            max={20}
            text={f.plural(w.hour, hours ?? work.hours)}
            oninput={study}
          />
          <div>
            <Button
              busy={life.busy}
              disabled={!work.exam || work.exam.entered || work.governs}
              onclick={() => life.do({ life: "exam" }, w.enteredNow)}
            >
              {w.enter}
            </Button>
          </div>
        </Card>
        <Card>
          <CardTitle title={w.interview} note={work.interview ? date(work.interview.day) : undefined} />
          {#if work.interview}
            {const question = $derived(life.rules.questions[work.interview.question]!)}
            {const post = $derived(work.interview.opening.post)}
            <PersonRow
              person={portrait(work.interview.with)}
              name={work.interview.with.name}
              role={fill(w.interviewWith, { title: titleOf(post.profession, post.level, data.person.female) })}
              note={said(question)}
            />
            <div class="answers">
              {#each question.answers as answer, choice (choice)}
                <Button busy={life.busy} onclick={() => life.do({ life: "answer", choice }, w.answered)}>
                  {said(answer)}
                </Button>
              {/each}
            </div>
          {:else}<p class="t-base muted">{w.noInterview}</p>{/if}
          <KeyValues
            rows={[
              { label: w.growth, value: w.afterYears },
              { label: w.risk, value: w.ifBad },
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={i18n.m.person.profession} />
          {#if work.job}
            <ItemRow
              title={titleOf(work.job.post.profession, work.job.post.level, data.person.female)}
              text={`${employerOf(work.job.post)}, ${fill(w.from, { date: date(work.job.since) })}`}
              tag={w.now}
              tone="you"
            />
            <Meter label={w.record} value={work.job.record} tone={levelTone(work.job.record)} />
            <KeyValues rows={[{ label: w.pay, value: money(work.job.post.pay) }]} />
            <div class="answers">
              <Button
                busy={life.busy}
                disabled={!work.job.raise}
                onclick={() => life.do({ life: "raise" }, w.askedRaise)}
              >
                {w.raise}
              </Button>
              <Button variant="danger" busy={life.busy} onclick={() => life.do({ life: "quit" }, w.quitDone)}>
                {w.quit}
              </Button>
            </div>
          {:else}
            <p class="t-base body">{fill(w.businessText, { money: money(work.businessCost) })}</p>
            <div>
              <Button busy={life.busy} disabled={work.governs || work.savings < work.businessCost} href="#/company">
                {w.business}
              </Button>
            </div>
          {/if}
        </Card>
      </div>
    {/if}
    <div class="three">
      <Card>
        <CardTitle title={m.where} />
        <Bars
          tone="you"
          most={100}
          rows={[
            { label: data.home.name, value: data.town, text: f.number(data.town) },
            ...data.regions
              .slice(0, 7)
              .map((region) => ({ label: game.name(region.place), value: region.known, text: f.number(region.known) })),
          ]}
        />
      </Card>
      <Card>
        <CardTitle title={m.who} />
        <KeyValues
          height={36}
          rows={data.opinion.map((points, crowd) => ({
            label: i18n.m.lists.groups[crowd]!,
            value: f.signed(points, 0),
            tone: points > 3 ? "positive" : points < -3 ? "critical" : "muted",
          }))}
        />
      </Card>
      <Card>
        <CardTitle title={m.party} />
        <Meter label={m.hold} value={data.hold} text={f.number(data.hold)} tone="you" />
        {#if data.leads}<p class="t-base body">{m.leadsIt}</p>{:else if data.party === null}<p class="t-base muted">
            {m.noParty}
          </p>{/if}
        <Button href="#/parties">{m.toParties}</Button>
        {#if data.promised.length}
          <CardTitle
            title={m.promised}
            note={data.judged ? fill(m.until, { date: date(data.judged) }) : undefined}
            small
          />
          <Rows items={data.promised} padding={6}>{#snippet row(law)}<ItemRow title={lawName(law)} />{/snippet}</Rows>
        {/if}
        {#if power.office}
          <CardTitle title={m.if} small />
          <Button variant="danger" onclick={() => (leaving = true)}>{m.resign}</Button>
        {/if}
      </Card>
    </div>
  </Board>
  <Dialog open={leaving} title={m.resign} onclose={() => (leaving = false)}>
    <p class="t-base body">{m.resignText}</p>
    {#snippet actions()}
      <Button onclick={() => (leaving = false)}>{m.stay}</Button>
      <Button
        variant="danger"
        onclick={async () => {
          if (await race.step({ do: "resign" }, m.resigned)) leaving = false;
        }}
      >
        {m.resign}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .offices {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: var(--space-8);
  }

  .offices button {
    min-height: 84px;
    border: 1px solid var(--line);
    border-radius: var(--radius-tile);
    background: none;
    padding: var(--space-10);
    text-align: left;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: var(--space-8);
  }

  .offices button:hover,
  .offices button[aria-pressed="true"] {
    border-color: var(--ink);
  }

  .offices .had {
    background: var(--raised);
  }

  .offices .now {
    background: var(--you);
    color: var(--bg);
  }

  .chosen {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-16);
  }

  .two {
    display: grid;
    grid-template-columns: minmax(0, 6fr) minmax(0, 4fr);
    gap: var(--gap-cards);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    text-align: left;
    padding: var(--space-8) var(--space-8) var(--space-8) 0;
    border-top: 1px solid var(--line);
  }

  thead th,
  thead td {
    border-top: 0;
    font-weight: 400;
  }

  .right {
    text-align: right;
  }

  .warn {
    color: var(--warning);
  }

  .answers {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }
</style>
