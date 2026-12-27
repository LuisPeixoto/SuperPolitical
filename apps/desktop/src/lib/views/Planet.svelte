<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PlanetInfo } from "../engine/far.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { decideFar } from "../stores/far.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone } from "../ui/types.ts";
  import { inBoth } from "../world/both.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { date } from "../world/text.ts";

  /** What does not wait for an election: weak signs, harvests, ports, projects of decades and who weighs in the world. */
  const m = $derived(i18n.m.far.planet);
  const f = $derived(format());
  let data = $state.raw<PlanetInfo | null>(null);
  let choosing = $state(false);
  $effect(() => {
    void [game.month, circle.changed];
    void ask("planet", { country: game.subject }).then((found) => (data = found));
  });
  const mine = $derived(data?.works.find((one) => one.mine));
  const most = $derived(Math.max(1, ...(data?.harvest.map((one) => one.loses) ?? [])));
  async function begin(project: number) {
    if (await decideFar({ planet: "project", project })) choosing = false;
  }
</script>

{#if !data}
  <Board><Loading lines={8} /></Board>
{:else}
  {const now = $derived(data)}
  <Board>
    <ScreenTitle title={m.title} sub={fill(m.sub, { value: `${f.number(now.warming / 1000, 2)} °C` })}>
      <CountryPicker />
    </ScreenTitle>
    <Card>
      <CardTitle title={m.signs} />
      <div class="grid">
        {#each now.signs as one (one.swan)}
          <section class={{ came: one.state === 1 }}>
            <span class="t-detail muted">{game.name(one.place)}, {date(one.since)}</span>
            <strong class="t-card-title-small">{inBoth(one.title)}</strong>
            <span class="t-base grow">{inBoth(one.text)}</span>
            {#if one.state === 1}
              <strong class="t-detail" style:color={tone("critical")}>{m.came}</strong>
            {:else if one.looked}
              <strong class="t-detail" style:color={tone(one.real ? "warning" : "positive")}>
                {one.real && one.due !== null ? fill(m.real, { day: date(one.due) }) : m.unreal}
              </strong>
            {/if}
            {#if now.head && one.state === 0}
              <div class="acts">
                {#if !one.looked}
                  <Button
                    size="small"
                    busy={circle.busy}
                    title={fill(i18n.m.far.strength, { value: 4 })}
                    onclick={() => decideFar({ planet: "look", swan: one.swan })}
                  >
                    {m.look}
                  </Button>
                {/if}
                {#if one.ready}<span class="t-detail">{m.prepared}</span>
                {:else}
                  <Button
                    size="small"
                    busy={circle.busy}
                    title={fill(i18n.m.far.strength, { value: 9 })}
                    onclick={() => decideFar({ planet: "ready", swan: one.swan })}
                  >
                    {m.ready}
                  </Button>
                {/if}
              </div>
            {/if}
          </section>
        {:else}<p class="t-lead muted">{m.noSigns}</p>{/each}
      </div>
    </Card>
    <Card>
      <CardTitle title={m.chains} />
      {#each now.chains as one, id (id)}
        <div class="chain">
          <span class="t-lead">
            {fill(m.chain, { port: game.name(one.port), hurt: game.name(one.hurt), days: f.number(one.days) })}
          </span>
          {#if now.head && one.mine && one.open}
            {#each m.chainActs as text, how (how)}
              <Button size="small" busy={circle.busy} onclick={() => decideFar({ planet: "chain", how })}>
                {text}
              </Button>
            {/each}
          {/if}
        </div>
      {:else}<p class="t-lead muted">{m.noChains}</p>{/each}
    </Card>
    <Card>
      <CardTitle title={m.projects} />
      {#if mine}
        <div class="own">
          <Meter
            label={`${m.mine}: ${inBoth(now.projects[mine.project]!)}`}
            value={mine.done / 10_000}
            text={f.percent(Math.round(mine.done / 10_000))}
          />
          {#if now.head}
            <Button
              size="small"
              busy={circle.busy}
              title={fill(i18n.m.far.strength, { value: 8 })}
              onclick={() => decideFar({ planet: "push" })}
            >
              {m.push}
            </Button>
          {/if}
        </div>
      {/if}
      {#if now.head}
        <Button size="small" onclick={() => (choosing = !choosing)}>{mine ? m.replace : m.choose}</Button>
        {#if choosing}
          <div class="acts">
            {#each now.projects as one, project (project)}
              <Button
                size="small"
                busy={circle.busy}
                disabled={mine?.project === project}
                onclick={() => begin(project)}
              >
                {inBoth(one)}
              </Button>
            {/each}
          </div>
        {/if}
      {/if}
      <div class="two">
        {#each now.works.filter((one) => !one.mine) as one (one.country.id)}
          <Meter
            small
            label={`${game.name(one.country)}: ${inBoth(now.projects[one.project]!)}`}
            value={one.done / 10_000}
            text={f.percent(Math.round(one.done / 10_000))}
          />
        {/each}
      </div>
    </Card>
    <Card>
      <CardTitle title={m.harvest} note={m.harvestText} />
      <div class="two">
        {#each now.harvest.slice(0, 12) as one (one.country.id)}
          <Meter
            small
            label={game.name(one.country)}
            value={(one.loses * 100) / most}
            tone="warning"
            text={f.percent(one.loses / 10)}
          />
        {/each}
      </div>
    </Card>
  </Board>
  <Panel width={420} label={m.order}>
    <CardTitle title={m.order} />
    {#each now.order as one, place (one.country.id)}
      <div class="rank t-lead">
        <span class="muted">{place + 1}</span><a href={`#/country/${one.country.id}`}>
          <strong>{game.name(one.country)}</strong>
        </a>
        <span style:color={tone(one.weight > one.before ? "positive" : one.weight < one.before ? "critical" : "muted")}>
          {f.number(one.weight)}
        </span>
      </div>
    {/each}
    <CardTitle title={m.moneys} />
    {#each now.moneys as one (one.id)}<Meter
        small
        label={m.money[one.id]}
        value={one.share / 10}
        tone="party-2"
        text={f.percent(Math.round(one.share / 10))}
      />{/each}
    <CardTitle title={m.tools} />
    {#each now.tools as one (one.id)}<Meter
        small
        label={m.tool[one.id]}
        value={one.share / 10}
        tone="warning"
        text={f.percent(Math.round(one.share / 10))}
      />{/each}
  </Panel>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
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

  section.came {
    border-color: var(--critical);
  }

  .grow {
    flex: 1;
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-6);
  }

  .chain {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-10);
  }

  .own {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: var(--space-14);
  }

  .two {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--space-10) var(--space-26);
  }

  .rank a {
    color: inherit;
    text-decoration: none;
  }

  .rank a:hover {
    text-decoration: underline;
  }

  .rank {
    display: grid;
    grid-template-columns: 24px 1fr auto;
    padding: var(--space-6) 0;
    border-top: 1px solid var(--line);
  }

  p {
    margin: 0;
  }
</style>
