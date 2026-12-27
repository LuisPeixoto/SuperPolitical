<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { AimName, GeneralInfo, WarInfo } from "../engine/far.ts";
  import type { PersonCard } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { command } from "../stores/far.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { date, portrait } from "../world/text.ts";

  /** The war from the table of who decides it: why, by whom, with what, what the papers say, and what it takes from home. */
  const m = $derived(i18n.m.far.war);
  const f = $derived(format());
  let data = $state.raw<WarInfo | null>(null);
  let at = $state(0);
  /** Fire is asked twice. */
  let sure = $state(false);
  $effect(() => {
    void [game.month, circle.changed, game.day];
    void ask("warroom", { country: game.subject }).then((found) => (data = found));
  });
  const room = $derived(data?.rooms[Math.min(at, data.rooms.length - 1)]);
  const aims: AimName[] = ["defend", "land", "remove", "honour", "distract"];
  const says: Tone[] = ["positive", "muted", "critical"];
  const low = (value: number): Tone => (value < 25 ? "critical" : value < 45 ? "warning" : "positive");
  const face = (one: GeneralInfo) => portrait(one.who as PersonCard);
  async function answer(how: number) {
    if (how === 2 && !sure) return void (sure = true);
    sure = false;
    await command({ warroom: "alarm", answer: how + 1 }, m.alarm.done[how]);
  }
</script>

{#if !data}
  <Board><Loading lines={8} /></Board>
{:else}
  {const now = $derived(data)}
  <Board>
    {#if room}
      <ScreenTitle
        title={room.enemy ? fill(m.title, { enemy: game.name(room.enemy) }) : m.inside}
        sub={fill(m.sub, { day: f.number(room.days) })}
      >
        <Figure label={m.dead} value={f.number(room.dead)} />
        <Figure label={m.support} value={f.percent(Math.round(room.support / 10))} />
        <CountryPicker />
      </ScreenTitle>
    {:else}
      <ScreenTitle title={m.none} sub={m.noneText}><CountryPicker /></ScreenTitle>
    {/if}
    {#if now.alarm && now.head}
      <div class="alarm">
        <strong class="t-screen-title">{m.alarm.title}</strong>
        <p class="t-lead">{sure ? m.alarm.sure : fill(m.alarm.text, { other: game.name(now.alarm.other) })}</p>
        <div class="grid">
          {#each m.alarm.answers as text, how (how)}
            <button type="button" class={{ fire: how === 2 }} disabled={circle.busy} onclick={() => answer(how)}>
              <strong class="t-card-title">{text}</strong><span class="t-base">{m.alarm.hints[how]}</span>
            </button>
          {/each}
        </div>
      </div>
    {/if}
    {#if room}
      {#if now.rooms.length > 1}
        <Chips
          label={m.none}
          options={now.rooms.map((one, id) => ({
            value: String(id),
            label: one.enemy ? game.name(one.enemy) : m.inside,
          }))}
          value={String(at)}
          onchange={(id) => (at = Number(id))}
        />
      {/if}
      <div class="pair">
        <Card>
          <CardTitle title={m.aim} note={room.told ? m.told : m.hidden} />
          <strong class="t-card-title">{m.aims[room.aim]}</strong>
          <span class="t-base muted">{m.aimText}</span>
          {#if now.head}
            <div class="chips">
              {#each aims as aim, id (aim)}
                <Button
                  size="small"
                  variant={room.aim === aim ? "soft" : "secondary"}
                  busy={circle.busy}
                  onclick={() => command({ warroom: "aim", aim: id, told: room.told })}
                >
                  {m.aims[aim]}
                </Button>
              {/each}
            </div>
            <Button
              size="small"
              busy={circle.busy}
              onclick={() => command({ warroom: "aim", aim: aims.indexOf(room.aim), told: !room.told })}
            >
              {room.told ? m.hide : m.tell}
            </Button>
          {/if}
        </Card>
        <Card>
          <CardTitle title={m.goods} note={m.sendText} />
          {#each room.goods as one, good (one.id)}
            <div class="good">
              <Meter label={m.good[one.id]} value={one.left} tone={low(one.left)} text="" />
              {#if now.head}
                <Button size="small" busy={circle.busy} onclick={() => command({ warroom: "send", good })}>
                  {m.send}
                </Button>
              {/if}
            </div>
          {/each}
        </Card>
      </div>
      <Card>
        <CardTitle title={m.general} />
        <div class="pair">
          <PersonRow
            person={face(room.general)}
            name={room.general.who.name}
            role={`${m.tempers[room.general.temper]}: ${m.temperTexts[room.general.temper]}`}
            note={m.skills[room.general.skill]}
            size={72}
          />
          <div class="bench">
            {#each room.bench as one, which (one.who.id)}
              <div class="good">
                <PersonRow
                  person={face(one)}
                  name={one.who.name}
                  role={m.tempers[one.temper]}
                  note={m.skills[one.skill]}
                />
                {#if now.head}
                  <Button size="small" busy={circle.busy} onclick={() => command({ warroom: "general", which })}>
                    {m.change}
                  </Button>
                {/if}
              </div>
            {/each}
          </div>
        </div>
      </Card>
      {#if now.head}
        <Card>
          <CardTitle title={m.orders} note={m.crimes[room.crimes]} />
          <div class="grid">
            {#each m.acts as text, how (how)}
              <button type="button" disabled={circle.busy} onclick={() => command({ warroom: "front", how })}>
                <strong class="t-card-title-small">{text}</strong><span class="t-detail muted">{m.actTexts[how]}</span>
              </button>
            {/each}
          </div>
          <Button href={`#/conflict/${room.conflict}`}>{m.peace}</Button>
        </Card>
      {/if}
    {/if}
    <div class="pair">
      <Card>
        <CardTitle title={m.home} note={m.rations[now.ration]} />
        <span class="t-base muted">{m.rationText}</span>
        {#if now.head}
          <div class="chips">
            {#each m.rations as text, level (level)}
              <Button
                size="small"
                variant={now.ration === level ? "soft" : "secondary"}
                busy={circle.busy}
                onclick={() => command({ warroom: "ration", level })}
              >
                {text}
              </Button>
            {/each}
          </div>
        {/if}
      </Card>
      {#if now.warheads}
        <Card>
          <CardTitle title={m.ladder} note={fill(m.ladderText, { count: f.number(now.warheads) })} />
          <ol>
            {#each m.steps as step, id (id)}
              <li class={{ now: id === now.ladder }}><span class="t-detail">{step}</span></li>
            {/each}
          </ol>
          {#if now.head}
            <div class="chips">
              <Button
                size="small"
                busy={circle.busy}
                disabled={now.ladder === 0}
                onclick={() => command({ warroom: "ladder", up: false })}
              >
                {m.down}
              </Button>
              <Button
                size="small"
                busy={circle.busy}
                disabled={now.ladder >= 4}
                onclick={() => command({ warroom: "ladder", up: true })}
              >
                {m.up}
              </Button>
            </div>
          {/if}
        </Card>
      {/if}
    </div>
  </Board>
  <Panel width={420} label={m.papers}>
    {#if room}
      <CardTitle title={m.papers} />
      <p class="t-detail muted">{room.asked !== null ? m.asked : m.papersText}</p>
      {#each room.reports as one, id (id)}
        <div class="paper">
          <span class="t-detail muted">{date(one.day)}</span>
          <strong class="t-lead" style:color={tone(says[one.says]!)}>
            {m.says[one.says]}{one.region ? `, ${one.region}` : ""}
          </strong>
          <span class="t-base">{fill(m.deaths, { count: f.number(one.dead) })}</span>
        </div>
      {/each}
      {#if now.head}<Button full busy={circle.busy} onclick={() => command({ warroom: "truth" })}>
          {m.truth}
        </Button>{/if}
      <CardTitle title={m.allies} />
      {#each room.allies as one, which (one.id)}
        <div class="good">
          <strong class="t-lead">{game.name(one)}</strong>
          {#if now.head}
            <Button size="small" busy={circle.busy} onclick={() => command({ warroom: "ally", which })}>
              {m.thank}
            </Button>
          {/if}
        </div>
      {:else}<p class="t-lead">{m.alone}</p>{/each}
      {#if room.allies.length}<p class="t-detail muted">{m.leaves}</p>{/if}
    {/if}
    <CardTitle title={m.after} />
    {#if now.after && (now.after.veterans > 0 || now.after.hate > 0)}
      <p class="t-lead">{m.veterans}: {f.number(now.after.veterans)}</p>
      <Meter label={m.care} value={now.after.care} tone={low(now.after.care)} text="" />
      <Meter label={m.hate} value={now.after.hate} tone="critical" text="" />
      {#if now.after.unjudged}<p class="t-base">{m.unjudged}</p>{/if}
      {#if now.head}
        {#each m.afters as text, how (how)}
          <Button full busy={circle.busy} onclick={() => command({ warroom: "after", how })}>{text}</Button>
        {/each}
      {/if}
    {:else}<EmptyState title={m.none} icon="defense" />{/if}
  </Panel>
{/if}

<style>
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--space-14);
    align-items: start;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: var(--space-12);
  }

  .grid button {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    padding: var(--space-14);
    text-align: left;
    color: var(--ink);
    background: var(--bg);
    border: 2px solid var(--line);
    border-radius: var(--radius-card);
  }

  .grid button:hover:not(:disabled) {
    border-color: var(--ink);
  }

  .alarm {
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
    padding: var(--space-20);
    background: var(--panel);
    border: 2px solid var(--critical);
    border-radius: var(--radius-card);
  }

  .alarm .fire {
    border-color: var(--critical);
  }

  .chips,
  .bench {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .bench {
    flex-direction: column;
  }

  .good {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: var(--space-14);
  }

  ol {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: var(--space-4);
    padding: 0;
    margin: 0;
    list-style: none;
  }

  li {
    padding: var(--space-8) var(--space-4) 0;
    color: var(--muted);
    border-top: 4px solid var(--line);
  }

  li.now {
    color: var(--ink);
    border-color: var(--critical);
  }

  .paper {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-8) 0;
    border-top: 1px solid var(--line);
  }

  p {
    margin: 0;
  }
</style>
