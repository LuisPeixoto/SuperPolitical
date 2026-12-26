<script lang="ts">
  import LineChart from "../charts/LineChart.svelte";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { MediaDetails, OutletInfo } from "../engine/institutions.ts";
  import type { IndicatorDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { bodyName } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone } from "../ui/types.ts";
  import Chat from "../world/Chat.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { axis, companyName } from "../world/economy.ts";
  import { framed, outletKind, outletName, sideOf, sideTones, subjects, tagOf } from "../world/institutions.ts";
  import { ago, people, portrait } from "../world/text.ts";
  import Rumours from "../world/Rumours.svelte";

  /** The same fact told by those who do not agree, what people write, and who is looking into what (MID-02, MID-03, MID-04, MID-07). */
  const m = $derived(i18n.m.institutions.media);
  const f = $derived(format());
  let mood = $state.raw<IndicatorDetails | null>(null);
  const followMood = follow<IndicatorDetails>((found) => (mood = found));
  $effect(() => {
    void game.month;
    const country = game.subject;
    followMood(String(country), () => ask("indicator", { name: "approval", country }));
  });
  /** Three that differ the most: a friend, one in the middle and an enemy. */
  function three(outlets: readonly OutletInfo[]): OutletInfo[] {
    const order = [...outlets].sort((a, b) => b.stance - a.stance);
    return order.length < 4 ? order : [order[0]!, order[Math.floor(order.length / 2)]!, order.at(-1)!];
  }
  const dig = (data: MediaDetails) => data.outlets.find((one) => one.dig);
  const line = $derived((mood?.line ?? []).slice(-24));
  const months = $derived((mood?.months ?? []).slice(-24));
</script>

<CountryView question="media">
  {#snippet children(data)}
    {const fact = $derived(data.facts[0])}
    {const digging = $derived(dig(data))}
    <div class="screen">
      <Panel width={560} label={m.title}>
        <CardTitle title={m.title} note={fact ? ago(fact.day) : undefined} main />
        <CountryPicker />
        {#if fact}
          {#each three(data.outlets) as outlet (outlet.at)}
            {const told = $derived(framed(fact, outlet))}
            {const side = $derived(sideOf(outlet.stance))}
            <Card>
              <CardTitle title={outletName(outlet.name)}>
                <Tag text={m.sides[side]!} tone={sideTones[side]} />
              </CardTitle>
              <p class="t-detail muted">
                {fill(m.line, {
                  kind: outletKind(outlet.name),
                  owner: outlet.owner ? companyName(outlet.owner) : m.independent,
                  credit: f.number(outlet.credit),
                })}
              </p>
              <h3 class="t-card-title">{told.title}</h3>
              <p class="t-base body">{told.text}</p>
              <ul>
                {#each told.points as point (point)}<li class="t-base">{point}</li>{/each}
              </ul>
              <div class="end t-detail">
                <span class="muted">{fill(m.audience, { people: people(outlet.audience) })}</span>
                <span style:color={tone(outlet.effect >= 0 ? "positive" : "critical")}>
                  {fill(m.effect, { value: f.signed(outlet.effect, 2) })}
                </span>
              </div>
            </Card>
          {/each}
        {:else}<p class="t-base muted">{m.noFact}</p>{/if}
        {#if data.mine}<Button icon="news" href="#/press">{m.call}</Button>{/if}
      </Panel>
      <section class="feed" aria-label={m.feed}>
        <CardTitle title={m.feed}>
          {#if data.account && game.home === data.place.id}<Button size="small" href="#/network">{m.write}</Button>{/if}
        </CardTitle>
        {#each data.chats as chat (chat.key)}<Chat {chat} />{:else}
          <p class="t-base muted">{m.noFact}</p>
        {/each}
      </section>
      <Panel width={400} label={m.mood}>
        <CardTitle title={m.mood} note={m.moodNote} />
        {#if line.length > 1}
          {const range = $derived(axis(line, 3))}
          <LineChart
            label={m.mood}
            series={[{ values: line, tone: "warning" }]}
            min={range.min}
            max={range.max}
            ticks={range.ticks}
            labels={[months[0]!, months.at(-1)!].map((day) => f.monthShort(asDate(day)))}
            format={(value) => f.percent(value)}
            height={150}
          />
        {/if}
        <CardTitle title={m.trends} />
        <Rows items={subjects(data.trends)} padding={8}>
          {#snippet row(one)}
            <a class="trend" href="#/news/{one.event.id}">
              <strong class="t-row">{tagOf(one.event)}</strong>
              <span class="t-base muted numbers">{f.compact(one.mentions)}</span>
              <span class="t-base numbers" style:color={tone(one.good >= 50 ? "positive" : "critical")}>
                {fill(i18n.m.institutions.network.goodOf, { value: f.percent(one.good) })}
              </span>
            </a>
          {/snippet}
        </Rows>
        <CardTitle title={m.digging} />
        {#if digging?.dig && digging.reporter}
          <PersonRow
            person={portrait(digging.reporter)}
            name={`${digging.reporter.name}, ${outletName(digging.name)}`}
            role={digging.dig.body === null ? m.digAny : fill(m.digText, { body: bodyName(digging.dig.body) })}
          />
          <Meter label={m.digChance} value={digging.dig.done} text={f.percent(digging.dig.done)} tone="warning" />
        {:else}<p class="t-base muted">{m.noDig}</p>{/if}
        <CardTitle title={m.rumours} />
        {#if data.rumours.length && game.home === data.place.id}<Rumours rumours={data.rumours} can />{:else}
          <p class="t-base muted">{m.noRumours}</p>
        {/if}
        <CardTitle title={m.all} />
        <Rows items={data.outlets} padding={8}>
          {#snippet row(one)}
            <ItemRow
              title={outletName(one.name)}
              text={fill(m.audience, { people: people(one.audience) })}
              tag={m.sides[sideOf(one.stance)]}
              tone={sideTones[sideOf(one.stance)]}
            />
          {/snippet}
        </Rows>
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

  .screen > :global(:first-child) {
    border-left: 0;
    border-right: 1px solid var(--line);
  }

  .screen > :global(:first-child > *) {
    flex: none;
  }

  .feed {
    flex: 1;
    min-width: 0;
    padding: var(--space-18) var(--space-20);
    overflow-y: auto;
  }

  ul {
    padding-left: var(--space-18);
    list-style: disc;
  }

  .end {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--space-8);
    border-top: 1px solid var(--line);
    padding-top: var(--space-10);
  }

  .trend {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: var(--space-12);
    color: inherit;
    text-decoration: none;
  }

  .trend strong {
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
