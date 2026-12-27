<script lang="ts">
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import Symbol from "../ui/Symbol.svelte";
  import type { Tone } from "../ui/types.ts";
  import Answers from "../world/Answers.svelte";
  import { officeOf } from "../world/news.ts";
  import { date, portrait } from "../world/text.ts";
  import { told } from "../world/votes.ts";

  /** Journalists ask and the player answers: what is said is checked, and becomes a headline (ELE-06). */
  const m = $derived(i18n.m.votes.press);
  const f = $derived(format());
  const me = $derived(race.career);
  const press = $derived(me?.press);
  const QUIET = 14;
  const open = $derived(press && !press.done);
  const at = $derived(press?.said.length ?? 0);
  const asks = $derived(at % Math.max(1, press?.journalists.length ?? 1));
  const question = $derived(race.rules?.questions.find((one) => one.number === press?.questions[at]));
  const right = $derived(press?.said.filter((one) => one.right).length ?? 0);
  const may = $derived(power.office !== null || race.campaign !== null);
  const stance = (value: number): [string, Tone] =>
    value < -35
      ? [m.hostile, "critical"]
      : value < -10
        ? [m.critical, "warning"]
        : value > 10
          ? [m.friendly, "positive"]
          : [m.neutral, "party-1"];
  const again = $derived(press ? press.day + QUIET : 0);
</script>

{#if !me || (!press && !open)}
  <div class="alone">
    <EmptyState main title={m.none} text={may ? m.noneText : m.noOffice} icon="news">
      {#if may}<Button variant="primary" busy={race.busy} onclick={() => race.step({ do: "press" })}>
          {m.open}
        </Button>{/if}
    </EmptyState>
  </div>
{:else if press}
  <div class="screen">
    <div class="stage">
      <div class="title">
        <Panel kind="float">
          <span class="t-caption live">{open ? i18n.m.votes.debate.live : date(press.day)}</span>
          <h1 class="t-title">{m.title}</h1>
        </Panel>
      </div>
      <Portrait person={portrait(me.person)} name={me.person.name} shape="photo" size={440} height={520} />
      <div class="desk">
        <Symbol size={64} />
        <strong class="t-title">
          {power.office ? officeOf(me.ladder.find((one) => one.now)?.seat ?? 0, false) : me.person.name}
        </strong>
      </div>
      <div class="room">
        {#each press.journalists as person, index (person.id)}
          {const paper = $derived(race.rules?.press[index])}
          <div class={{ asks: open && index === asks }}>
            <PersonRow
              person={portrait(person)}
              name={person.name}
              role={told(paper)}
              note={stance(paper?.stance ?? 0)[0]}
              size={44}
            />
          </div>
        {/each}
      </div>
    </div>
    <div class="board">
      {#if open && question}
        <Card>
          <PersonRow
            person={portrait(press.journalists[asks]!)}
            name={press.journalists[asks]!.name}
            role={told(race.rules?.press[asks])}
            size={60}
          />
          <h2 class="t-title">{told(question)}</h2>
        </Card>
        <CardTitle title={m.how} note={f.plural(m.left, press.questions.length - at)} />
        <Answers {question} columns={1} busy={race.busy} onsay={(choice) => race.step({ do: "reply", choice })} />
      {:else}
        <Card>
          <CardTitle title={m.over} />
          <p class="t-base body">{fill(m.overText, { date: date(again) })}</p>
          {#if may && (game.day ?? 0) >= again}
            <Button variant="primary" busy={race.busy} onclick={() => race.step({ do: "press" })}>{m.open}</Button>
          {/if}
        </Card>
      {/if}
      <div class="pair">
        <Card>
          <CardTitle title={m.room} small />
          <Meter
            label={m.tension}
            value={press.tension}
            text={f.number(press.tension)}
            tone={press.tension > 55 ? "critical" : "warning"}
          />
          <Meter label={m.control} value={100 - press.tension * 0.8} text={f.number(100 - press.tension * 0.8)} />
          <Meter
            label={m.truth}
            value={(right * 100) / Math.max(1, at)}
            text={at ? f.percent((right * 100) / at) : "—"}
            tone="you"
          />
        </Card>
        <Card>
          <CardTitle title={m.headlines} small />
          <Rows items={[...press.said].reverse().slice(0, 4)} padding={6}>
            {#snippet row(one)}
              {const asked = $derived(race.rules?.questions.find((other) => other.number === one.question))}
              <ItemRow
                title={!one.right ? m.wrong : one.points > 2 ? fill(m.good, { name: me.person.name }) : m.bad}
                text={told(asked?.answers[one.choice])}
                tag={fill(m.country, { value: f.signed(one.points / 4) })}
                tone={one.points > 0 ? "positive" : "critical"}
              />
            {/snippet}
          </Rows>
        </Card>
      </div>
      {#if open && at > 0}<div class="end">
          <Button onclick={() => race.step({ do: "endPress" })}>{m.end}</Button>
        </div>{/if}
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

  .stage {
    position: relative;
    width: 52%;
    flex: none;
    min-width: 0;
    background: repeating-linear-gradient(90deg, var(--panel) 0 60px, var(--raised) 60px 120px);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-end;
    padding: var(--space-20);
    overflow-y: auto;
  }

  .title {
    position: absolute;
    left: 20px;
    top: 18px;
  }

  .live {
    color: var(--critical);
  }

  .desk {
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--space-20) var(--space-40);
    display: flex;
    align-items: center;
    gap: var(--space-20);
    margin-top: calc(-1 * var(--space-20));
    position: relative;
  }

  .room {
    width: 100%;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
    gap: var(--space-10);
    margin-top: var(--space-20);
  }

  .room div {
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-tile);
    padding: var(--space-10);
  }

  .room .asks {
    border-color: var(--you);
  }

  .board {
    flex: 1;
    min-width: 0;
    padding: var(--page-padding);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
  }

  .board > :global(*) {
    flex-shrink: 0;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--gap-cards);
  }

  .end {
    display: flex;
    justify-content: flex-end;
  }

  @media (max-width: 1500px) {
    .stage {
      width: 40%;
    }
  }
</style>
