<script lang="ts">
  import BarChart from "../charts/BarChart.svelte";
  import LineChart from "../charts/LineChart.svelte";
  import type { ServicesDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import Outbreak from "../world/Outbreak.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import Figures from "../world/Figures.svelte";
  import { axis, digits } from "../world/economy.ts";
  import { people } from "../world/text.ts";

  /** Hospitals and schools of a country: what there is, who waits and what comes out of them (SOC-06, SOC-08). */
  const m = $derived(i18n.m.services);
  type Region = ServicesDetails["regions"][number];
  const f = $derived(format());
  const grade = (value: number): Tone => (value > 75 ? "positive" : value > 50 ? "warning" : "critical");
</script>

<CountryView question="services">
  {#snippet children(data)}
    {const lines = $derived(axis(data.schooling.trend))}
    <div class="sides">
      <Board>
        <ScreenTitle title={m.health} sub={fill(m.healthSub, { place: game.name(data.place) })}>
          <Figures>
            <Figure label={m.busy} value={f.percent(data.busy)} valueTone={data.busy > 95 ? "critical" : undefined} />
            <Figure label={m.waiting} value={f.plural(i18n.m.units.days, data.waiting)} />
          </Figures>
          <CountryPicker />
        </ScreenTitle>
        <div class="pair">
          <Card>
            <CardTitle title={data.epidemic ? m.epidemicNow : m.noEpidemic}>
              {#if data.epidemic}<Tag text={m.epidemic} tone="critical" />{/if}
            </CardTitle>
            <Outbreak />
            {#if data.epidemic}
              <Meter
                label={m.severity}
                value={data.epidemic.severity}
                text={f.percent(data.epidemic.severity)}
                tone="critical"
              />
              <p class="t-detail body">{f.plural(m.epidemicEnds, data.epidemic.months)}</p>
            {:else}
              <p class="t-detail muted">
                {data.sinceEpidemic > 500 ? m.never : f.plural(m.sinceEpidemic, data.sinceEpidemic)}
              </p>
            {/if}
            <Meter
              label={m.vaccinated}
              value={data.vaccinated}
              text={f.percent(data.vaccinated)}
              tone={grade(data.vaccinated)}
            />
          </Card>
          <Card>
            <CardTitle title={m.results} />
            <KeyValues
              rows={[
                {
                  label: i18n.m.society.names.life,
                  value: fill(i18n.m.units.years, { value: f.number(data.life.value, 1) }),
                },
                {
                  label: i18n.m.society.names.babies,
                  value: fill(i18n.m.units.perThousand, { value: f.number(data.babies.value, 1) }),
                },
                { label: m.quality, value: fill(i18n.m.units.ofHundred, { value: f.number(data.health) }) },
              ]}
            />
          </Card>
        </div>
        <div class="pair">
          <Card>
            <CardTitle title={m.network} />
            <KeyValues
              rows={[
                { label: m.beds, value: people(data.beds) },
                {
                  label: m.missingBeds,
                  value: people(data.missingBeds),
                  tone: data.missingBeds > 0 ? "critical" : "positive",
                },
                { label: m.doctors, value: people(data.doctors) },
              ]}
            />
            <p class="t-caption muted end">{m.derived}</p>
          </Card>
          <Card>
            <CardTitle title={m.regions} />
            {@render places(data.regions, "health")}
          </Card>
        </div>
      </Board>
      <Board>
        <ScreenTitle title={m.school} sub={m.schoolSub}>
          <Figures>
            <Figure
              label={m.literacy}
              value={f.percent(data.literacy.value, 1)}
              onopen={() => (location.hash = "/indicator/literacy")}
            />
            <Figure label={m.outside} value={people(data.outside)} valueTone="warning" />
          </Figures>
        </ScreenTitle>
        <div class="pair">
          <Card>
            <CardTitle title={m.stages} note={m.stagesNote} />
            <BarChart
              label={m.stages}
              max={100}
              height={220}
              bars={data.stages.map((value, at) => ({
                name: m.stagesAre[at]!,
                value,
                text: f.number(value),
                tone: at < 3 ? "party-1" : "warning",
              }))}
            />
          </Card>
          <Card>
            <CardTitle title={m.lines} />
            <LineChart
              label={m.lines}
              series={[
                {
                  values:
                    data.schooling.trend.length > 1
                      ? data.schooling.trend
                      : [data.schooling.value, data.schooling.value],
                  tone: "party-1",
                },
              ]}
              min={lines.min}
              max={lines.max}
              ticks={lines.ticks}
              labels={[i18n.m.units.inTwelve, i18n.m.time.today]}
              format={(value) => f.percent(value, digits(lines.ticks))}
              height={170}
            />
            <p class="t-detail late">{m.late}</p>
          </Card>
        </div>
        <div class="pair">
          <Card>
            <CardTitle title={m.structure} />
            <KeyValues
              rows={[
                { label: m.pupils, value: people(data.pupils) },
                { label: m.teachers, value: people(data.teachers) },
                { label: m.places, value: people(data.places) },
                { label: m.quality, value: fill(i18n.m.units.ofHundred, { value: f.number(data.school) }) },
              ]}
            />
          </Card>
          <Card>
            <CardTitle title={m.regions} />
            {@render places(data.regions, "school")}
          </Card>
        </div>
      </Board>
    </div>
  {/snippet}
</CountryView>

{#snippet places(regions: readonly Region[], key: "health" | "school")}
  <Table
    label={`${m.regions}: ${key === "health" ? m.health : m.school}`}
    rows={regions}
    id={(row: Region) => String(row.place.id)}
    height={240}
    onopen={(row: Region) => (location.hash = `/region/${row.place.id}`)}
    columns={[
      {
        key: "name",
        label: m.region,
        width: 50,
        text: (row: Region) => row.place.name,
        sort: (row: Region) => row.place.name,
      },
      {
        key: "people",
        label: i18n.m.place.people,
        width: 25,
        align: "right",
        text: (row: Region) => people(row.people),
        sort: (row: Region) => row.people,
      },
      {
        key: "value",
        label: m.mark,
        width: 25,
        align: "right",
        text: (row: Region) => f.number(row[key]),
        sort: (row: Region) => row[key],
        tone: (row: Region) => grade(row[key]),
      },
    ]}
  />
{/snippet}

<style>
  .sides {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    overflow-y: auto;
  }

  .sides > :global(:first-child) {
    border-right: 1px solid var(--line);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--gap-cards);
  }

  .end {
    margin-top: auto;
  }

  .late {
    color: var(--warning);
  }

  @media (max-width: 1300px) {
    .sides {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
