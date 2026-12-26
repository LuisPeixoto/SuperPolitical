<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { LifeDetails, WorkDetails } from "../engine/lives.ts";
  import type { PersonDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import Board from "../shell/Board.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import Timeline from "../ui/Timeline.svelte";
  import { life } from "../stores/life.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { doing, kinOf, titleOf } from "../world/lives.ts";
  import { race } from "../stores/race.svelte.ts";
  import Bars from "../world/Bars.svelte";
  import { format } from "../stores/game.svelte.ts";
  import { biography } from "../world/person.ts";
  import { address, belief, date, portrait, profession } from "../world/text.ts";

  /** The character of the player: who they are and what they lived (PER-03). */
  const m = $derived(i18n.m.profile);
  const words = $derived(i18n.m.traits);
  let me = $state.raw<PersonDetails | null>(null);
  let nobody = $state(false);
  let mine = $state.raw<LifeDetails | null>(null);
  let work = $state.raw<WorkDetails | null>(null);
  let leaving = $state(false);
  const l = $derived(i18n.m.lives);
  const money = (value: number) => format().money(value, mine?.coin ?? "USD");

  $effect(() => {
    void [game.month, power.changed];
    void Promise.all([ask("life", {}), ask("work", {})])
      .then((found) => ([mine, work] = found))
      .catch(() => {});
    void ask("person", { id: null })
      .then((found) => (me = found))
      .catch(() => (nobody = true));
  });
</script>

{#if nobody}
  <Board><EmptyState icon="character" title={i18n.m.person.nobody} text={i18n.m.person.nobodyText} /></Board>
{:else if !me}
  <Board><Loading lines={8} /></Board>
{:else}
  <aside>
    <Portrait person={portrait(me)} name={me.name} shape="photo" size={0} height={390} />
    <div>
      <h1 class="t-title">{me.name}</h1>
      <p class="t-lead muted plain">{fill(m.of, { age: me.age, profession: profession(me, me.traits) })}</p>
    </div>
    <KeyValues
      rows={[
        { label: i18n.m.person.degree, value: words.degrees[me.traits.degree] ?? "" },
        ...(me.home ? [{ label: m.home, value: me.home.name }] : []),
        { label: m.nationality, value: game.name(me.country) },
        ...(work?.job && life.rules
          ? [
              {
                label: i18n.m.person.profession,
                value: titleOf(work.job.post.profession, work.job.post.level, me.female),
              },
            ]
          : []),
        ...(mine ? [{ label: l.me.worth, value: money(mine.savings) }] : []),
        ...(work?.salary ? [{ label: l.work.salary, value: money(work.salary) }] : []),
        ...(mine?.office
          ? [
              { label: l.me.capital, value: `${format().number(mine.office.capital)} ${l.me.ofHundred}` },
              { label: l.me.days, value: format().number(mine.office.days) },
            ]
          : []),
        ...(me.alive ? [{ label: m.alive, value: m.living, tone: "positive" as const }] : []),
      ]}
      height={48}
    />
    {#if mine && mine.energy !== null}
      <Meter
        label={l.me.energy}
        value={mine.energy}
        text={`${mine.energy} ${l.me.ofHundred}`}
        tone={mine.energy < 35 ? "critical" : mine.energy < 60 ? "warning" : "positive"}
      />
    {/if}
    <div class="actions">
      {#if me.home}<Button full href={address(me.home)}>{m.city}</Button>{/if}
      {#if me.alive && mine && !mine.waiting}
        <Button variant="danger" full onclick={() => (leaving = true)}>{l.me.retire}</Button>
      {/if}
      {#if mine?.past.length}<Button full href="#/legacy">{l.me.legacy}</Button>{/if}
    </div>
  </aside>
  <Board>
    {#if me.death !== null}<p class="t-lead">{fill(m.dead, { date: date(me.death), age: me.age })}</p>{/if}
    {#if mine}
      <div class="grid">
        <Card>
          <CardTitle title={l.family.title} />
          {#if mine.family.length}
            <Rows items={mine.family.slice(0, 6)} padding={8}>
              {#snippet row(one)}
                <a href="#/person/{one.person.id}">
                  <PersonRow
                    person={portrait(one.person)}
                    name={one.person.name}
                    role={fill(l.family.line, { kind: kinOf(one), age: one.person.age })}
                    note={one.ambition > 70 && one.person.age >= 25 && !one.leads && !one.office
                      ? l.family.wants
                      : doing(one)}
                  />
                </a>
              {/snippet}
            </Rows>
          {:else}<p class="t-base muted">{l.family.none}</p>{/if}
          {#if mine.close !== null && mine.family.length}
            <Meter
              label={l.family.close}
              value={mine.close}
              tone={mine.close < 40 ? "critical" : mine.close < 65 ? "warning" : "positive"}
            />
            <p class="t-detail body">{mine.close < 45 ? l.family.away : l.family.fine}</p>
          {/if}
          <Button busy={life.busy} onclick={() => life.do({ life: "family" }, l.family.visited)}>
            {l.family.visit}
          </Button>
        </Card>
        <Card>
          <CardTitle title={l.me.lifeGoals} />
          {#each mine.goals as one (one.goal)}
            <Meter label={words.goals[one.goal] ?? ""} value={one.done} text={format().percent(one.done)} tone="you" />
          {/each}
          <CardTitle title={l.work.learn} />
          {#if work?.course && life.rules}
            {const course = $derived(life.rules.courses[work.course.course]!)}
            <p class="t-row">
              {fill(l.work.learning, {
                course: i18n.language === "pt-BR" ? course.pt : course.en,
                months: format().plural(l.work.learnNote, work.course.left),
              })}
            </p>
          {:else if work && life.rules}
            <Rows items={life.rules.courses.slice(0, 7)} padding={6}>
              {#snippet row(course, at)}
                <div class="course">
                  <span>
                    <span class="t-row">{i18n.language === "pt-BR" ? course.pt : course.en}</span>
                    <span class="t-caption muted">
                      {format().plural(l.work.learnNote, course.months)}, {money(work!.courseCost[at] ?? 0)}
                    </span>
                  </span>
                  <Button
                    size="small"
                    busy={life.busy}
                    disabled={(work!.courseCost[at] ?? 0) > work!.savings}
                    onclick={() => life.do({ life: "course", course: at }, l.work.started)}
                  >
                    {l.work.start}
                  </Button>
                </div>
              {/snippet}
            </Rows>
          {/if}
        </Card>
        <Card>
          <CardTitle title={l.family.clans} note={l.family.clansNote} />
          {#if mine.clans.length}
            <Rows items={mine.clans} padding={8}>
              {#snippet row(clan)}
                <a href="#/person/{clan.root.id}">
                  <PersonRow
                    person={portrait(clan.root)}
                    name={fill(l.family.clan, { name: clan.root.name.split(" ").at(-1)! })}
                    role={format().plural(l.family.clanCount, clan.count)}
                    note={clan.people.map((one) => one.name).join(", ")}
                    state={format().number(clan.weight)}
                  />
                </a>
              {/snippet}
            </Rows>
          {:else}<p class="t-base muted">{l.family.noClans}</p>{/if}
        </Card>
      </div>
    {/if}
    <div class="grid">
      <Card>
        <CardTitle title={i18n.m.person.skills} />
        {#each words.skills as label, i (i)}<Meter {label} value={me.traits.skills[i] ?? 0} />{/each}
      </Card>
      <Card>
        <CardTitle title={i18n.m.person.nature} />
        {#each words.nature as label, i (i)}<Meter {label} value={me.traits.nature[i] ?? 0} tone="party-1" />{/each}
      </Card>
      <Card>
        <CardTitle title={m.beliefs} />
        <KeyValues rows={words.beliefs.map((label, i) => ({ label, value: belief(i, me!.traits.beliefs[i] ?? 50) }))} />
      </Card>
    </div>
    {#if race.career}
      {const f = $derived(format())}
      {const career = $derived(race.career)}
      <div class="grid">
        <Card>
          <CardTitle title={i18n.m.votes.career.where} />
          <Bars
            tone="you"
            most={100}
            rows={[
              { label: career.home.name, value: career.town, text: f.number(career.town) },
              ...career.regions
                .slice(0, 5)
                .map((one) => ({ label: game.name(one.place), value: one.known, text: f.number(one.known) })),
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={i18n.m.votes.career.who} />
          <KeyValues
            rows={career.opinion.map((points, crowd) => ({
              label: i18n.m.lists.groups[crowd]!,
              value: f.signed(points, 0),
              tone: points > 3 ? "positive" : points < -3 ? "critical" : "muted",
            }))}
          />
          <Button href="#/career">{i18n.m.votes.race.nav.career}</Button>
        </Card>
      </div>
    {/if}
    <Card>
      <CardTitle title={m.story} note={m.storyNote} />
      <Timeline moments={biography(me)} label={m.story} />
    </Card>
  </Board>
  <Dialog open={leaving} title={l.me.retire} onclose={() => (leaving = false)}>
    <p class="t-base body">{l.me.retireText}</p>
    {#snippet actions()}
      <Button onclick={() => (leaving = false)}>{i18n.m.votes.career.stay}</Button>
      <Button
        variant="danger"
        busy={life.busy}
        onclick={async () => {
          if (await life.do({ life: "retire" }, l.me.retired)) location.hash = "/legacy";
        }}
      >
        {l.me.retire}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  aside {
    width: 430px;
    flex: none;
    padding: var(--space-18) var(--space-20);
    border-right: 1px solid var(--line);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  a {
    color: inherit;
    text-decoration: none;
  }

  a:hover {
    background: var(--raised);
  }

  .plain {
    font-weight: 400;
  }

  .actions {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .course {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-10);
  }

  .course > :global(.button) {
    flex: none;
  }

  .course > span {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-width: 0;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  @media (max-width: 1500px) {
    aside {
      width: 320px;
    }
  }
</style>
