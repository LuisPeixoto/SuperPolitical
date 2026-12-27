<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { ArticleName, CharterInfo } from "../engine/regimes.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { rule } from "../stores/regimes.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { likely } from "../world/likely.svelte.ts";
  import { date } from "../world/text.ts";

  /** The rules of a country, article by article, who holds them up and every way to change them. */
  const m = $derived(i18n.m.regimes);
  const f = $derived(format());
  let data = $state.raw<CharterInfo | null>(null);
  /** What the player rewrote and did not send yet, by the number of the article. */
  let draft = $state<Record<number, number>>({});
  $effect(() => {
    void [game.month, circle.changed];
    void ask("charter", { country: game.subject }).then((found) => (data = found));
  });
  const texts = (id: ArticleName): readonly string[] => m.texts[id];
  const changes = $derived(Object.entries(draft).map(([at, text]) => [Number(at), text] as [number, number]));
  const holds: Tone[] = ["critical", "warning", "muted", "positive", "positive"];
  function rewrite(at: number, article: CharterInfo["articles"][number]) {
    const next = ((draft[at] ?? article.now) + 1) % article.texts;
    const { [at]: _, ...others } = draft;
    draft = next === article.now ? others : { ...others, [at]: next };
  }
  async function begin(way: number) {
    if (await rule({ regime: "change", way, articles: changes }, m.begun)) draft = {};
  }
</script>

{#if !data}
  <Board><Loading lines={8} /></Board>
{:else}
  {const now = $derived(data)}
  <Board>
    <ScreenTitle title={m.forms[now.form]} sub={now.votes ? m.sub.votes : m.sub.none}><CountryPicker /></ScreenTitle>
    {#if now.change}
      {const change = $derived(now.change)}
      <Card>
        <CardTitle
          title={fill(m.going, { way: m.ways[change.way]! })}
          note={fill(m.until, { day: date(change.due) })}
        />
        <div class="line t-lead">
          <span>{m.odds}: <strong>{likely(change.hope)}</strong></span>
          {#if change.way >= 3}<span style:color={tone(change.known > 1 ? "critical" : "warning")}>
              {m.known[change.known]}
            </span>{/if}
          {#if now.mine}<Button busy={circle.busy} onclick={() => rule({ regime: "desist" })}>{m.desist}</Button>{/if}
        </div>
      </Card>
    {/if}
    <div class="articles">
      {#each now.articles as article, at (article.id)}
        {const text = $derived(draft[at] ?? article.now)}
        <button
          type="button"
          class={{ changed: draft[at] !== undefined }}
          disabled={!now.mine || !!now.change}
          onclick={() => rewrite(at, article)}
          data-article={article.id}
        >
          <span class="t-base muted">{at + 1}. {m.articles[article.id]}</span>
          <strong class="t-card-title">{texts(article.id)[text]}</strong>
        </button>
      {/each}
    </div>
    {#if now.mine && !now.change}
      <Card>
        <CardTitle title={m.change} note={changes.length ? undefined : m.changeText} />
        <div class="ways">
          {#each now.ways as one (one.way)}
            <section>
              <strong class="t-card-title-small">{m.ways[one.way]}</strong>
              <span class="t-detail muted">{m.wayTexts[one.way]}</span>
              <span class="t-base">{m.odds}: {likely(one.hope)}</span>
              <Button
                full
                busy={circle.busy}
                disabled={!changes.length || (one.way === 0 && changes.length > 1) || (one.way < 3 && !now.head)}
                title={one.way === 0 ? m.one : undefined}
                onclick={() => begin(one.way)}
              >
                {fill(i18n.m.supply.strength, { value: m.prices[one.way]! })}
              </Button>
            </section>
          {/each}
        </div>
      </Card>
    {/if}
    {#if !now.votes}
      <Card>
        <CardTitle title={m.rule} note={fill(m.silenced, { count: f.number(now.silenced) })} />
        <Meter label={m.resistance} value={now.resistance} tone="critical" text="" />
        {#if now.head}
          <div class="ways">
            {#each m.rules as title, how (how)}
              <section>
                <strong class="t-card-title-small">{title}</strong>
                <span class="t-detail muted">{m.ruleTexts[how]}</span>
                <Button full busy={circle.busy} onclick={() => rule({ regime: "rule", how })}>{title}</Button>
              </section>
            {/each}
          </div>
        {/if}
      </Card>
    {/if}
  </Board>
  <Panel width={420} label={m.pillars}>
    <CardTitle title={m.pillars} />
    {#each now.pillars as one, pillar (one.id)}
      <div class="pillar">
        <span>
          <strong class="t-lead">{m.names[one.id]}</strong><span class="t-detail" style:color={tone(holds[one.holds]!)}>
            {m.holds[one.holds]}
          </span>
        </span>
        {#if now.mine}
          <Button size="small" busy={circle.busy} title={m.winText} onclick={() => rule({ regime: "pillar", pillar })}>
            {m.win}
          </Button>
        {/if}
      </div>
    {/each}
    {#if now.crown}
      <CardTitle title={m.crown} />
      <p class="t-lead">{f.plural(m.heir, now.crown.heir)}. {now.crown.heir < 18 ? m.regent : ""}</p>
      <Meter label={m.love} value={now.crown.love} tone="party-2" text="" />
      {#if now.head}
        <div class="two">
          {#each m.crowns as title, how (how)}
            <Button size="small" full busy={circle.busy} onclick={() => rule({ regime: "crown", how })}>{title}</Button>
          {/each}
        </div>
      {/if}
    {/if}
    <CardTitle title={m.regions} />
    {#each now.leaving as one (one.region.id)}
      <div class="region">
        <strong class="t-lead">{game.name(one.region)}</strong>
        <Tag text={m.states[one.state]!} tone={one.state === 3 ? "critical" : one.state ? "positive" : "muted"} />
        <span class="t-base wide">{fill(m.wish, { value: f.percent(one.wish) })}</span>
        {#if now.head}
          <div class="acts">
            {#each m.regionActs as title, how (how)}
              <Button
                size="small"
                busy={circle.busy}
                onclick={() => rule({ regime: "region", region: one.region.id, how })}
              >
                {title}
              </Button>
            {/each}
          </div>
        {/if}
      </div>
    {:else}<p class="t-base muted">{m.noRegions}</p>{/each}
  </Panel>
{/if}

<style>
  .articles {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-10);
  }

  .articles button {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    padding: var(--space-14) var(--space-16);
    text-align: left;
    color: var(--ink);
    background: var(--panel);
    border: 2px solid var(--line);
    border-radius: var(--radius-card);
  }

  .articles button:hover:not(:disabled) {
    border-color: var(--ink);
  }

  .articles .changed {
    border-color: var(--you);
  }

  .line {
    display: flex;
    align-items: center;
    gap: var(--space-26);
  }

  .ways {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: var(--space-12);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    padding: var(--space-14);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  section .muted {
    flex: 1;
  }

  .pillar,
  .pillar > span {
    display: flex;
  }

  .pillar {
    align-items: center;
    justify-content: space-between;
    padding: var(--space-8) 0;
    border-top: 1px solid var(--line);
  }

  .pillar > span {
    flex-direction: column;
    gap: var(--space-2);
  }

  .region {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: var(--space-6);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  .wide,
  .acts {
    grid-column: 1 / -1;
  }

  .acts,
  .two {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-6);
  }

  p {
    margin: 0;
  }
</style>
