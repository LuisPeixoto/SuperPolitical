<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { RaceDetails } from "../engine/elections.ts";
  import type { EventInfo } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import CauseChain from "../ui/CauseChain.svelte";
  import ChoiceCard from "../ui/ChoiceCard.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import SegmentedBar from "../ui/SegmentedBar.svelte";
  import { officeOf, story } from "../world/news.ts";
  import { date, portrait } from "../world/text.ts";

  /** The day something ended: what was lost, what is left and the ways to go on (PER-09). */
  const m = $derived(i18n.m.votes.fall);
  const f = $derived(format());
  // This page has no frame around it, so it asks for the rules by itself.
  void Promise.all([power.load(), race.load(), institutions.load()]).catch(() => (location.hash = "/"));
  const me = $derived(race.career);
  const fall = $derived(me?.fall);
  let chain = $state.raw<EventInfo[]>([]);
  let vote = $state.raw<RaceDetails | null>(null);
  $effect(() => {
    if (!fall || !me) return;
    void ask("event", { id: fall.event }).then((found) => (chain = found));
    if (fall.race !== null)
      void ask("vote", { country: me.country, race: fall.race }).then((found) => (vote = found.race));
  });
  const court = $derived(me?.court);
  const ended = $derived(fall?.kind === 4 ? court?.vote : null);
  const law = $derived(i18n.m.institutions.fall);
  let way = $state("/career");
  const next = $derived(me?.ladder.find((one) => one.seat === fall?.seat)?.vote);
  async function go(to: string) {
    await race.step({ do: "seen" });
    location.hash = to;
  }
</script>

{#if !power.rules || !race.known}
  <div class="alone"><Loading lines={6} /></div>
{:else if !me || !fall}
  <main class="alone">
    <h1 class="t-title">{i18n.m.votes.career.title}</h1>
    <EmptyState title={i18n.m.votes.career.none} text="" icon="character">
      <Button href="#/career">{i18n.m.votes.race.nav.career}</Button>
    </EmptyState>
  </main>
{:else}
  {const last = $derived(vote?.rounds.at(-1))}
  {const mine = $derived(last && vote?.you !== null ? last.runners.indexOf(vote!.you!) : -1)}
  {const best = $derived(last && vote?.best !== null ? last.runners.indexOf(vote!.best!) : -1)}
  <main>
    <section class="front">
      <div class="photo">
        <Portrait person={portrait(me.person)} name={me.person.name} shape="photo" size={0} height={620} />
      </div>
      <div class="words">
        <span class="t-base muted">{date(fall.day)}</span>
        <h1 class="t-display">{m.titles[fall.kind]}</h1>
        <p class="t-lead">
          {fill(m.office, { office: officeOf(fall.seat, true, me.person.female), place: game.name(fall.place) })}
        </p>
      </div>
    </section>
    <section class="page">
      {#if last && mine >= 0 && best >= 0}
        <Card>
          <CardTitle title={m.vote} />
          <SegmentedBar
            label={m.vote}
            showLabels
            parts={[
              {
                value: last.shares[best]!,
                tone: "party-1",
                label: fill(m.theirs, {
                  value: f.percent(last.shares[best]!, 1),
                  name: vote!.candidates[vote!.best!]!.person.name,
                }),
              },
              {
                value: Math.max(0, 100 - last.shares[best]! - last.shares[mine]!),
                tone: "undecided",
                label: fill(m.rest, {
                  value: f.percent(Math.max(0, 100 - last.shares[best]! - last.shares[mine]!), 1),
                }),
              },
              {
                value: last.shares[mine]!,
                tone: "you",
                label: fill(m.yours, { value: f.percent(last.shares[mine]!, 1) }),
              },
            ]}
          />
          {#if vote?.recount === null}<Button busy={race.busy} onclick={() => race.step({ do: "contest" })}>
              {m.recount}
            </Button>{/if}
        </Card>
      {/if}
      {#if ended}
        <Card>
          <CardTitle title={law.vote} />
          <SegmentedBar
            label={law.vote}
            showLabels
            parts={[
              {
                value: ended.votes[0],
                tone: "critical",
                label: fill(i18n.m.institutions.justice.for, { count: f.number(ended.votes[0]) }),
              },
              {
                value: ended.votes[2],
                tone: "positive",
                label: fill(i18n.m.institutions.justice.withYou, { count: f.number(ended.votes[2]) }),
              },
            ]}
          />
        </Card>
      {/if}
      {#if chain.length}
        <Card>
          <CardTitle title={m.how} />
          <CauseChain
            label={m.how}
            causes={[...chain]
              .reverse()
              .slice(-5)
              .map((one, at, all) => {
                const { title, icon, tone } = story(one, all[at - 1]);
                return { icon, tone, text: title };
              })}
          />
        </Card>
      {/if}
      <div class="pair">
        <Card>
          <CardTitle title={m.lose} />
          <KeyValues
            rows={[
              { label: m.lostOffice, value: m.today, tone: "critical" },
              { label: m.team, value: m.goes, tone: "critical" },
              ...(court?.barred
                ? [
                    {
                      label: law.barred,
                      value: fill(law.barredUntil, { date: date(court.barred) }),
                      tone: "critical" as const,
                    },
                  ]
                : []),
              ...(court?.fine ? [{ label: law.fine, value: f.compact(court.fine), tone: "critical" as const }] : []),
              ...(court?.years
                ? [{ label: law.prison, value: f.plural(law.prisonOf, court.years), tone: "critical" as const }]
                : []),
            ]}
          />
        </Card>
        <Card>
          <CardTitle title={m.keep} />
          <KeyValues
            rows={[
              { label: fill(m.reputation, { place: me.home.name }), value: f.number(me.town), tone: "positive" },
              { label: m.savings, value: f.compact(me.savings) },
              { label: m.strength, value: f.number(me.strength) },
              ...(court?.open
                ? [
                    {
                      label: law.case,
                      value: fill(law.open, {
                        stage: i18n.m.institutions.justice.stages[court.open.stage]!.toLocaleLowerCase(i18n.language),
                      }),
                      tone: "warning" as const,
                    },
                  ]
                : []),
            ]}
          />
        </Card>
      </div>
      <h2 class="t-card-title">{m.life}</h2>
      <div class="pair">
        <ChoiceCard
          title={m.again}
          text={next ? fill(m.againText, { date: date(next) }) : ""}
          icon="elections"
          selected={way === "/career"}
          onclick={() => (way = "/career")}
        />
        <ChoiceCard
          title={m.movement}
          text={m.movementText}
          icon="society"
          selected={way === "/movements"}
          onclick={() => (way = "/movements")}
        />
        <ChoiceCard
          title={m.found}
          text={m.foundText}
          icon="politics"
          selected={way === "/found"}
          onclick={() => (way = "/found")}
        />
        <ChoiceCard
          title={m.watch}
          text={m.watchText}
          icon="world"
          selected={way === "/world"}
          onclick={() => (way = "/world")}
        />
      </div>
      <footer><Button variant="primary" size="large" busy={race.busy} onclick={() => go(way)}>{m.go}</Button></footer>
    </section>
  </main>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  main:not(.alone) {
    height: 100%;
    min-width: 0;
    display: grid;
    grid-template-columns: minmax(340px, 40%) minmax(0, 1fr);
  }

  .front {
    background: var(--panel);
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  .photo {
    filter: saturate(0.35);
  }

  .words {
    padding: var(--space-40);
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .page {
    min-width: 0;
    overflow-y: auto;
    padding: var(--space-40);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .page > :global(*) {
    flex-shrink: 0;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: var(--gap-cards);
  }

  footer {
    margin-top: auto;
    display: flex;
    justify-content: flex-end;
  }
</style>
