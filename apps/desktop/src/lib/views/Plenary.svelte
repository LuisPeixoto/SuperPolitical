<script lang="ts">
  import { untrack } from "svelte";
  import { hemicycle } from "../charts/geometry.ts";
  import { ask } from "../engine/client.ts";
  import type { BillDetails } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { lawName, partyName, power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import { tone } from "../ui/types.ts";
  import { portrait } from "../world/text.ts";
  import Brand from "../world/day/Brand.svelte";

  /** The floor while the votes come in, one light at a time. Who has not decided stays dark, and there is still time to cross the room. */
  let { number }: { number: number } = $props();
  const m = $derived(i18n.m.play.plenary);
  const f = $derived(format());
  let bill = $state.raw<BillDetails | null>(null);
  let missing = $state(false);
  let lit = $state(0);
  let result = $state<"passed" | "failed" | null>(null);
  let running = $state(false);
  const country = $derived(power.office?.country ?? game.subject);
  $effect(() => {
    if (!power.known) void power.load();
    void power.changed;
    const [wanted, from] = [number, country];
    if (untrack(() => result)) return;
    void ask("bill", { number: wanted, country: from }).then(
      (found) => (bill = found),
      () => (missing = untrack(() => bill) === null),
    );
  });

  // The three wings of the room: for, still open, and against.
  const seats = $derived(
    bill ? hemicycle(bill.members, bill.members > 300 ? 13 : bill.members > 60 ? 7 : 3, 190, 620) : [],
  );
  const size = $derived(!bill ? 0 : bill.members > 300 ? 9.5 : bill.members > 60 ? 14 : 24);
  const side = (at: number): "yes" | "open" | "no" =>
    !bill ? "open" : at < bill.count.yes ? "yes" : at < bill.count.yes + bill.count.open ? "open" : "no";
  /** A vote comes from anywhere in the room, so the lights follow no order that could be guessed. */
  const turn = (at: number) => (at * 7919) % Math.max(1, seats.length);
  const on = $derived(seats.map((_, at) => side(at) !== "open" && turn(at) < lit));
  const yes = $derived(on.filter((is, at) => is && side(at) === "yes").length);
  const no = $derived(on.filter((is, at) => is && side(at) === "no").length);
  $effect(() => {
    const all = seats.length;
    if (!all) return;
    const calm =
      matchMedia("(prefers-reduced-motion: reduce)").matches || document.documentElement.dataset.motion === "reduced";
    if (calm) return void (lit = all);
    const step = Math.max(1, Math.round(all / 130));
    const beat = setInterval(() => {
      if (lit >= all) clearInterval(beat);
      else lit += step;
    }, 70);
    return () => clearInterval(beat);
  });
  const counted = $derived(seats.length > 0 && lit >= seats.length);
  const deciding = $derived(
    bill
      ? [...bill.rows].filter((row) => row.leader && row.count.open > 0).sort((a, b) => b.count.open - a.count.open)[0]
      : undefined,
  );

  async function close() {
    if (!bill) return;
    running = true;
    const { number: id, house, needed, law } = bill;
    // Who can calls the vote now. While the bill is still in a committee it cannot be called, and the days take it there.
    if (power.can("callVote")) await ask("act", { do: "callVote", bill: id }).catch(() => null);
    // The day of the vote is lived like any other. The panel says what the parliament really decided.
    for (let step = 0; step < 400; step += 1) {
      // A committee takes weeks, and nothing is voted before its day. A day with something to live stops the time, and it goes on.
      const left = (bill?.due ?? 0) - (game.day ?? 0);
      await game.advance(left > 40 ? "month" : left > 9 ? "week" : "day");
      while (game.pulse.advancing) await new Promise((done) => setTimeout(done, 40));
      const now = await ask("bill", { number: id, country }).catch(() => null);
      const tally = now?.tallies[house];
      if (now && tally && tally.yes + tally.no > 0) {
        bill = { ...now, count: tally, house };
        result = tally.yes >= needed ? "passed" : "failed";
        break;
      }
      if (now) bill = now;
      if (!now) {
        // The bill left the parliament: the record says how it ended.
        const news = await ask("events", { kind: "country", id: country, only: ["laws"], limit: 12 }).catch(() => []);
        const end = news.find((one) => one.law === law && (one.kind === LAW_PASSED || one.kind === LAW_REJECTED));
        result = end?.kind === LAW_REJECTED ? "failed" : "passed";
        break;
      }
    }
    lit = seats.length;
    running = false;
  }
  /** The numbers of these events in the engine. */
  const [LAW_PASSED, LAW_REJECTED] = [38, 39];
</script>

<main>
  {#if missing}
    <div class="alone">
      <EmptyState main title={i18n.m.vote.none} text={i18n.m.vote.noneText} icon="laws">
        <Button href="#/vote">{m.back}</Button>
      </EmptyState>
    </div>
  {:else if bill}
    <Brand title={fill(m.title, { law: lawName(bill.law) })} text={f.date(asDate(game.day ?? 0))}>
      <Button href={`#/vote/${bill.number}`}>{m.back}</Button>
    </Brand>
    <h1 class="count">
      <strong class="t-display-large" style:color={tone("positive")}>{f.number(yes)}</strong>
      <span class="t-panel-title">{fill(m.needs, { count: f.number(bill.needed) })}</span>
      <strong class="t-display-large" style:color={tone("warning")}>{f.number(no)}</strong>
    </h1>
    <svg viewBox="-650 -650 1300 670" role="img" aria-label={`${i18n.m.vote.yes} ${yes}, ${i18n.m.vote.no} ${no}`}>
      {#each seats as seat, at (at)}
        <g
          class={{ on: on[at] }}
          fill={on[at] ? tone(side(at) === "yes" ? "positive" : "warning") : tone("off")}
          transform={`translate(${seat.x.toFixed(1)} ${seat.y.toFixed(1)})`}
        >
          <circle cy={-size * 0.55} r={size * 0.52} />
          <path d={`M${-size * 0.95} ${size}a${size * 0.95} ${size * 0.95} 0 0 1 ${size * 1.9} 0Z`} />
        </g>
      {/each}
    </svg>
    <div class="low">
      <div class="who">
        {#if result}
          <strong class="t-display" style:color={tone(result === "passed" ? "positive" : "critical")}>
            {m[result]}
          </strong>
        {:else if deciding?.leader && counted}
          <Portrait
            person={portrait(deciding.leader)}
            name={deciding.leader.name}
            shape="photo"
            size={92}
            height={108}
            silent
          />
          <span>
            <strong class="t-card-title">{fill(m.waits, { name: deciding.leader.name })}</strong>
            <span class="t-base">{partyName(deciding.kind)}. {fill(m.leads, { count: deciding.seats })}</span>
          </span>
        {:else}<strong class="t-card-title">{m.voting}</strong>{/if}
      </div>
      <p class="t-card-title" aria-live="polite">{result ? "" : f.plural(m.left, seats.length - yes - no)}</p>
      <div class="acts">
        {#if !result}
          {#if deciding && power.can("persuade")}
            <Button
              size="large"
              full
              busy={power.busy}
              onclick={() => power.act({ do: "persuade", bill: bill!.number, party: deciding.at }, i18n.m.vote.talked)}
            >
              {m.talk}
            </Button>
          {/if}
          {#if deciding && power.can("offer")}
            <Button
              size="large"
              full
              busy={power.busy}
              onclick={() => power.act({ do: "offer", bill: bill!.number, party: deciding.at }, i18n.m.vote.given)}
            >
              {m.give}
            </Button>
          {/if}
          {#if !game.shared}
            <Button size="large" full variant="primary" busy={running} onclick={close}>
              {bill.due - (game.day ?? 0) <= 1 ? m.close : m.until}
            </Button>
          {/if}
        {/if}
      </div>
    </div>
  {/if}
</main>

<style>
  main {
    position: relative;
    height: 100%;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    background: linear-gradient(var(--panel) 38%, var(--bg) 38%);
  }

  .alone {
    height: 100%;
    display: grid;
    place-items: center;
  }

  .count {
    position: relative;
    margin: 0;
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: var(--space-40);
  }

  .count span {
    color: var(--body);
    font-weight: 400;
  }

  svg {
    flex: 1;
    min-height: 0;
    width: 100%;
  }

  g {
    transition: fill var(--motion-fast) var(--easing);
  }

  .low {
    position: relative;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: end;
    gap: var(--space-26);
    padding: 0 var(--space-40) var(--space-40);
  }

  .who {
    display: flex;
    align-items: center;
    gap: var(--space-16);
  }

  .who > span {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    color: var(--body);
  }

  .who > span strong {
    color: var(--ink);
  }

  p {
    margin: 0;
  }

  .acts {
    justify-self: end;
    width: min(340px, 100%);
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }
</style>
