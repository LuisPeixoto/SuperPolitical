<script lang="ts">
  import type { WorkInfo, WorksDetails } from "../engine/government.ts";
  import type { FoundPlace } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Mark } from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power, said, workName } from "../stores/power.svelte.ts";
  import Bar from "../ui/Bar.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Panel from "../ui/Panel.svelte";
  import Rows from "../ui/Rows.svelte";
  import Select from "../ui/Select.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { companyName } from "../world/economy.ts";
  import TownSearch from "../world/TownSearch.svelte";
  import { people } from "../world/text.ts";

  /** Every large work of a country, stage by stage, on the map and up close (INF-01, INF-02, INF-03). */
  const m = $derived(i18n.m.works);
  const f = $derived(format());
  let chosen = $state<number | null>(null);
  let planning = $state(false);
  let kind = $state("1");
  let town = $state.raw<FoundPlace | null>(null);
  const icons = ["health", "education", "infrastructure", "environment", "energy", "world", "safety", "social"];
  const rule = (number: number) => power.rules?.works.find((one) => one.number === number);
  const shade = (work: WorkInfo): Tone =>
    work.trouble >= 2 ? "critical" : work.trouble || work.late > 3 ? "warning" : "positive";
  const situation = (work: WorkInfo): string =>
    work.trouble === 0 && work.late > 3 ? f.plural(m.lateBy, work.late) : m.troubles[work.trouble]!;
  const year = (day: number) => String(asDate(day).getUTCFullYear());
  /** A country works on what is large; who governs a place sees everything there. */
  const mine = $derived(power.office !== null && power.can("work") && power.office.country === game.subject);
  const offered = $derived(
    (power.rules?.works ?? []).filter((one) => {
      const level = power.office?.level;
      return level === "nation" || one.level === "town" || (level === "region" && one.level === "region");
    }),
  );
  function marks(data: WorksDetails): Mark[] {
    const spot = ([longitude, latitude]: [number, number]) => ({ longitude, latitude });
    return [
      ...data.opened.slice(0, 12).map((one, at) => ({
        key: `open${at}`,
        ...spot(one.at),
        icon: icons[rule(one.kind)?.service ?? 2]!,
        tone: "off" as Tone,
        label: `${workName(one.kind)}, ${one.town.name}`,
      })),
      ...data.works.map((work) => ({
        key: work.number,
        ...spot(work.at),
        icon: icons[rule(work.kind)?.service ?? 2]!,
        tone: shade(work),
        label: `${workName(work.kind)}, ${work.town.name}`,
        onopen: () => (chosen = work.number),
      })),
    ];
  }
</script>

<CountryView question="works">
  {#snippet children(data)}
    {const work = $derived(data.works.find((one) => one.number === chosen) ?? data.works[0])}
    <div class="screen">
      <div class="stage">
        <WorldMap
          label={m.title}
          only={data.place.id}
          selected={{ kind: "country", id: data.place.id }}
          focus={{ kind: "country", id: data.place.id }}
          marks={marks(data)}
        />
        <div class="title">
          <Panel kind="float">
            <h1 class="t-title">{m.title}</h1>
            <span class="t-caption muted">{f.plural(m.sub, data.works.length)}</span>
            <CountryPicker />
          </Panel>
        </div>
        <div class="legend">
          <Panel kind="float">
            <Legend
              items={[
                { label: m.legend.fine, tone: "positive" },
                { label: m.legend.slow, tone: "warning" },
                { label: m.legend.stopped, tone: "critical" },
                { label: m.legend.opened, tone: "off" },
              ]}
            />
          </Panel>
        </div>
      </div>
      <div class="board">
        <Card>
          <CardTitle title={m.list}>
            {#if mine}<Button variant="primary" onclick={() => (planning = true)}>{m.new}</Button>{/if}
          </CardTitle>
          {#if data.works.length}
            <table>
              <thead class="t-caption muted">
                <tr>
                  <th scope="col">{m.work}</th><th scope="col">{m.stage}</th>
                  <th scope="col" class="wide">{m.progress}</th><th scope="col" class="right">{m.cost}</th>
                  <th scope="col" class="right">{m.delivery}</th><th scope="col" class="right">{m.situation}</th>
                </tr>
              </thead>
              <tbody>
                {#each data.works as one (one.number)}
                  <tr class={["t-row", { on: one.number === work?.number }]}>
                    <th scope="row">
                      <button type="button" class="t-row" onclick={() => (chosen = one.number)}>
                        {workName(one.kind)}, {one.town.name}
                      </button>
                    </th>
                    <td>{said(power.rules?.workStages[one.stage]?.name)}</td>
                    <td class="wide">
                      <Bar value={one.stage < 6 ? one.stage * 2 : one.done} tone={shade(one)} size="large" />
                    </td>
                    <td class="right numbers">{f.compact(one.cost + one.extra)}</td>
                    <td class="right numbers">{year(one.opens)}</td>
                    <td class="right" style:color={tone(shade(one))}>{situation(one)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {:else}<p class="t-detail muted">{m.none}</p>{/if}
        </Card>
        {#if work}
          <div class="pair">
            <Card>
              <CardTitle title={`${workName(work.kind)}, ${work.town.name}`} small>
                <Tag text={situation(work)} tone={shade(work)} />
              </CardTitle>
              <ol>
                {#each power.rules?.workStages ?? [] as stage, at (stage.id)}
                  <li class="t-base">
                    <i style:background={tone(at < work.stage ? "positive" : at === work.stage ? shade(work) : "off")}
                    ></i>
                    <span>{said(stage.name)}</span>
                    <span class="t-caption muted">{at === work.stage && at === 6 ? f.percent(work.done) : ""}</span>
                  </li>
                {/each}
              </ol>
              <KeyValues
                height={32}
                rows={[
                  { label: m.initial, value: f.compact(work.cost) },
                  {
                    label: m.added,
                    value: work.extra ? `+${f.compact(work.extra)}` : "0",
                    tone: work.extra > work.cost * 0.1 ? "critical" : "ink",
                  },
                  { label: m.paid, value: f.compact(work.paid) },
                  { label: m.served, value: people(work.served) },
                  { label: m.builder, value: work.company ? companyName(work.company) : m.direct },
                ]}
              />
            </Card>
            <Card>
              <CardTitle title={m.can} small />
              {#if work.trouble < 2}<p class="t-base body">{m.fine}</p>{:else}
                <Rows items={m.ways.map(([title, text], how) => ({ title: title!, text: text!, how }))} padding={8}>
                  {#snippet row(way)}
                    <ItemRow title={way.title} text={way.text}>
                      {#if mine}
                        <Button
                          size="small"
                          busy={power.busy}
                          onclick={() => power.act({ do: "unblock", work: work.number, how: way.how }, m.chosen)}
                        >
                          {m.choose}
                        </Button>
                      {/if}
                    </ItemRow>
                  {/snippet}
                </Rows>
              {/if}
            </Card>
          </div>
        {/if}
        <div class="figures">
          <Card>
            <Figure
              label={m.invested}
              value={f.compact(data.invested)}
              change={fill(m.ofBudget, { value: f.compact(data.budget) })}
            />
          </Card>
          <Card><Figure label={m.jobs} value={people(data.jobs)} /></Card>
          <Card>
            <Figure label={m.worn} value={f.number(data.worn)} valueTone={data.worn ? "critical" : undefined} />
          </Card>
          <Card><Figure label={m.opened} value={f.number(data.openedThisYear)} /></Card>
        </div>
      </div>
    </div>
    <Dialog open={planning} title={m.newTitle} onclose={() => (planning = false)}>
      <Select
        label={m.kind}
        options={offered.map((one) => ({ value: String(one.number), label: said(one.name) }))}
        value={kind}
        onchange={(value) => (kind = value)}
      />
      <p class="t-detail muted">{fill(m.minMonths, { count: rule(Number(kind))?.months ?? 0 })}</p>
      <TownSearch
        label={m.city}
        inside
        country={game.subject}
        region={power.office?.level === "region" ? power.office.place.id : undefined}
        chosen={town?.id}
        onpick={(place) => (town = place)}
      />
      {#if !town}<p class="t-detail muted">{i18n.m.play.works.pickCity}</p>{/if}
      {#snippet actions()}
        <Button onclick={() => (planning = false)}>{i18n.m.ministries.keep}</Button>
        <Button
          variant="primary"
          disabled={!town}
          busy={power.busy}
          onclick={async () => {
            if (town && (await power.act({ do: "build", work: Number(kind), town: town.id }, m.begun)))
              planning = false;
          }}
        >
          {m.begin}
        </Button>
      {/snippet}
    </Dialog>
  {/snippet}
</CountryView>

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .stage {
    position: relative;
    width: 44%;
    flex: none;
    border-right: 1px solid var(--line);
  }

  .title,
  .legend {
    position: absolute;
    left: 20px;
  }

  .title {
    top: 18px;
  }

  .legend {
    bottom: 16px;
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

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th {
    font-weight: 400;
    text-align: left;
  }

  tbody tr > * {
    border-top: 1px solid var(--line);
    padding: var(--space-6) var(--space-10) var(--space-6) 0;
  }

  tbody button {
    background: none;
    border: 0;
    padding: 0;
    color: inherit;
    font-weight: 600;
    text-align: left;
  }

  tbody button:hover,
  .on button {
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .right {
    text-align: right;
  }

  .wide {
    width: 18%;
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  ol {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  ol li {
    display: flex;
    align-items: center;
    gap: var(--space-10);
  }

  ol i {
    width: 10px;
    height: 10px;
    border-radius: var(--radius-pill);
    flex: none;
  }

  ol span:last-child {
    margin-left: auto;
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: var(--gap-cards);
  }

  @media (max-width: 1500px) {
    .stage {
      width: 34%;
    }

    .wide {
      display: none;
    }
  }
</style>
