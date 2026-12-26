<script lang="ts">
  import QuestCard from "../world/QuestCard.svelte";
  import { ask } from "../engine/client.ts";
  import type { MonthDetails } from "../engine/government.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import LineChart from "../charts/LineChart.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { lawName, power } from "../stores/power.svelte.ts";
  import type { PersonDetails } from "../engine/types.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import Symbol from "../ui/Symbol.svelte";
  import { actText, metricText } from "../world/decisions.ts";
  import { axis } from "../world/economy.ts";
  import EventList from "../world/EventList.svelte";
  import { story } from "../world/news.ts";
  import { date, portrait } from "../world/text.ts";

  /** The month that ended, as a page to read: what the player did, what the world did alone and what comes next (REL-05). */
  const m = $derived(i18n.m.month);
  const f = $derived(format());
  let data = $state.raw<MonthDetails | null>(null);
  // This page has no frame around it, so it asks for the rules by itself.
  void power.load().catch(() => {});
  let me = $state.raw<PersonDetails | null>(null);
  $effect(() => {
    void game.month;
    void ask("month", {})
      .then((found) => (data = found))
      .catch(() => (location.hash = "/world"));
    void ask("person", { id: null })
      .then((found) => (me = found))
      .catch(() => {});
  });
  /** The headline is the largest thing of the month at home. */
  const headline = $derived.by(() => {
    if (!data) return "";
    const large = data.home.find((event) => ![5, 12, 15, 37, 42, 47, 51, 54].includes(event.kind));
    return large ? `${story(large).title}.` : data.crisis ? m.crisis : m.quiet;
  });
  const moved = (now: number, before: number) =>
    Math.abs(now - before) < 0.05
      ? m.same
      : fill(now > before ? m.up : m.down, { value: f.number(Math.abs(now - before), 1) });
</script>

{#if !data || !power.rules}
  <div class="alone"><Loading lines={8} /></div>
{:else}
  {const marks = $derived(axis(data.approval))}
  <main>
    <section class="front">
      <Symbol size={56} on="accent" />
      <p class="t-lead">{fill(m.range, { from: date(data.from), to: date(data.to) })}</p>
      <h1 class="t-display">{headline}</h1>
      {#if data.home[0]}<p class="t-control-large">{story(data.home[0]).text}</p>{/if}
      <div class="faces">
        {#if me}<Portrait person={portrait(me)} name={me.name} shape="photo" size={300} height={300} />{/if}
        {#each data.home.filter((event) => event.person && !event.person.you).slice(0, 1) as event (event.id)}
          <Portrait person={portrait(event.person!)} name={event.person!.name} shape="photo" size={300} height={300} />
        {/each}
      </div>
      <dl>
        <div>
          <dt class="t-base">{m.popularity}</dt>
          <dd class="t-figure numbers">{f.percent(data.approval.at(-1) ?? 0)}</dd>
          <dd class="t-base">{moved(data.approval.at(-1) ?? 0, data.approval.at(-2) ?? data.approval.at(-1) ?? 0)}</dd>
        </div>
        <div>
          <dt class="t-base">{m.base}</dt>
          <dd class="t-figure numbers">{f.number(data.inside)}</dd>
        </div>
        <div>
          <dt class="t-base">{m.inflation}</dt>
          <dd class="t-figure numbers">{f.percent(data.inflation, 1)}</dd>
          <dd class="t-base">{moved(data.inflation, data.inflationBefore)}</dd>
        </div>
      </dl>
    </section>
    <section class="page">
      <QuestCard />
      <div class="two">
        <Card>
          <CardTitle title={m.decided} />
          {#if data.decided.length}
            <Rows items={data.decided} padding={8}>
              {#snippet row(one)}
                <ItemRow
                  title={actText(one.act)}
                  text={date(one.day)}
                  tag={one.expected ? metricText(one.metric, one.expected) : undefined}
                  tone="you"
                />
              {/snippet}
            </Rows>
          {:else}<p class="t-base muted">{m.nothing}</p>{/if}
        </Card>
        <Card>
          <CardTitle title={m.alone} />
          {#if data.away.length}<EventList events={data.away} short />{:else}<p class="t-base muted">{m.calm}</p>{/if}
        </Card>
      </div>
      <Card>
        <CardTitle title={m.home} />
        {#if data.home.length}<EventList events={data.home} />{:else}<p class="t-base muted">{m.quiet}</p>{/if}
      </Card>
      <div class="two">
        <Card>
          <CardTitle title={m.popularity} />
          <LineChart
            label={m.popularity}
            series={[
              {
                values: data.approval.length > 1 ? data.approval : [data.approval[0] ?? 0, data.approval[0] ?? 0],
                tone: "you",
              },
            ]}
            min={marks.min}
            max={marks.max}
            ticks={marks.ticks}
            labels={[f.monthShort(asDate(data.to - Math.max(0, data.approval.length - 1) * 30)), i18n.m.time.today]}
            format={(value) => f.percent(value)}
            height={180}
          />
        </Card>
        <Card>
          <CardTitle title={m.accounts} />
          <KeyValues
            rows={[
              { label: m.came, value: f.compact(data.came), tone: "positive" },
              { label: m.went, value: f.compact(data.went), tone: "critical" },
              {
                label: m.result,
                value: f.compact(data.came - data.went),
                tone: data.came >= data.went ? "positive" : "critical",
              },
              { label: m.closes, value: m.yes, tone: "positive" },
            ]}
          />
        </Card>
      </div>
      <Card>
        <CardTitle title={m.next} />
        {#if data.next.length}
          <ul class="next">
            {#each data.next as one (one.day + String(one.law))}
              <li>
                <strong class="t-lead you">{date(one.day)}</strong>
                <span class="t-base">{lawName(one.law)}: {i18n.m.stagesOfLaw[one.stage]?.toLocaleLowerCase()}</span>
              </li>
            {/each}
          </ul>
        {:else}<p class="t-base muted">{m.noNext}</p>{/if}
      </Card>
      <footer>
        <Button size="large" href="#/decisions">{m.causes}</Button>
        <Button size="large" variant="primary" href={power.office ? "#/cabinet" : "#/world"}>{m.go}</Button>
      </footer>
    </section>
  </main>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  main {
    height: 100%;
    min-width: 0;
    display: grid;
    grid-template-columns: minmax(380px, 40%) minmax(0, 1fr);
  }

  .front {
    overflow-y: auto;
    background: var(--you);
    color: var(--bg);
    padding: var(--space-40);
    display: flex;
    flex-direction: column;
    gap: var(--space-20);
  }

  .front h1 {
    overflow-wrap: anywhere;
  }

  .faces {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-14);
  }

  dl {
    margin-top: auto;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-20);
  }

  dl div {
    border-top: 2px solid var(--bg);
    padding-top: var(--space-8);
  }

  dd {
    margin: 0;
  }

  .page {
    min-width: 0;
    overflow-y: auto;
    padding: var(--space-40);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .front > :global(*),
  .page > :global(*) {
    flex-shrink: 0;
  }

  .two {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--gap-cards);
  }

  .next {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: var(--space-14);
  }

  .next li {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .you {
    color: var(--you);
  }

  footer {
    margin-top: auto;
    display: flex;
    justify-content: flex-end;
    gap: var(--space-10);
  }
</style>
