<script lang="ts">
  import Ring from "../charts/Ring.svelte";
  import type { ForcesDetails } from "../engine/affairs.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Mark } from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Icon from "../ui/Icon.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import { tone } from "../ui/types.ts";
  import { branchIcons, branchTones, levelTone, programOf, said } from "../world/affairs.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { people, portrait } from "../world/text.ts";

  /** Army, navy and air force: who serves, how ready they are, what is built and what it costs (DEF-01, DEF-10). */
  const m = $derived(i18n.m.affairs.forces);
  const f = $derived(format());
  let share = $state<number | null>(null);
  let asking = $state<"service" | "mobilize" | "program" | null>(null);
  let level = $state("0");
  let called = $state(50_000);
  let program = $state("");
  const marks = (data: ForcesDetails): Mark[] =>
    data.bases
      .filter((one) => one.at)
      .map((one, at) => ({
        key: at,
        longitude: one.at![0],
        latitude: one.at![1],
        icon: branchIcons[one.branch]!,
        tone: branchTones[one.branch]!,
        label: `${m.branches[one.branch]}, ${one.place.name}`,
      }));
  const offered = (data: ForcesDetails) =>
    (world.rules?.programs ?? []).filter(
      (one) =>
        data.active[one.force]! > 0 &&
        one.cost <= data.free &&
        !data.programs.some((running) => running.kind === one.number),
    );
</script>

<CountryView question="forces">
  {#snippet children(data)}
    {const mine = $derived(data.commanders !== null && world.governs(data.place.id))}
    {const part = $derived(share ?? data.split.equipment)}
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
            <span class="t-caption muted">{fill(m.sub, { place: game.name(data.place) })}</span>
            <CountryPicker />
          </Panel>
        </div>
        <div class="legend">
          <Panel kind="float">
            <Legend items={m.branches.map((label, at) => ({ label, tone: branchTones[at]! }))} />
          </Panel>
        </div>
      </div>
      <div class="board">
        <div class="three">
          {#each m.branches as name, at (name)}
            <Card>
              <header>
                <span class="ring" style:color={tone(branchTones[at])}><Icon name={branchIcons[at]!} size={22} /></span>
                <div>
                  <strong class="t-card-title">{name}</strong>
                  <p class="t-caption muted">{fill(m.active, { people: people(data.active[at]!) })}</p>
                </div>
              </header>
              <KeyValues
                height={30}
                rows={[
                  { label: m.bases, value: f.number(data.bases.filter((one) => one.branch === at).length) },
                  {
                    label: m.share,
                    value: f.percent(
                      (data.active[at]! * 100) /
                        Math.max(
                          1,
                          data.active.reduce((a, b) => a + b, 0),
                        ),
                    ),
                  },
                  { label: m.modern, value: f.percent(data.modern[at]!), tone: levelTone(data.modern[at]!) },
                ]}
              />
              <Meter label={m.ready} value={data.ready[at]!} text={f.percent(data.ready[at]!)} tone={branchTones[at]} />
            </Card>
          {/each}
        </div>
        <div class="two">
          <Card>
            <CardTitle title={m.compared} note={m.comparedNote} />
            <Bars
              most={100}
              rows={data.compared.map((one) => ({
                label: game.name(one.place),
                value: one.power,
                text: f.number(one.power, 1),
                tone: one.place.id === data.place.id ? "you" : "party-1",
              }))}
            />
          </Card>
          <Card>
            <CardTitle
              title={m.budget}
              note={fill(m.budgetNote, { money: f.money(data.money, data.coin), share: f.percent(data.share, 1) })}
            />
            <div class="money">
              <Ring
                label={m.budget}
                size={140}
                title={f.percent(data.split.wages)}
                sub={m.staff}
                parts={[
                  { value: data.split.wages, tone: "off", label: m.wages },
                  { value: data.split.use, tone: "positive", label: m.use },
                  { value: data.split.equipment, tone: "you", label: m.equipment },
                ]}
              />
              <Legend
                items={[
                  { label: `${m.wages} ${f.percent(data.split.wages)}`, tone: "off" },
                  { label: `${m.use} ${f.percent(data.split.use)}`, tone: "positive" },
                  { label: `${m.equipment} ${f.percent(data.split.equipment)}`, tone: "you" },
                ]}
              />
            </div>
            <Slider
              label={m.invest}
              min={5}
              max={50}
              step={1}
              disabled={!mine}
              value={part}
              text={f.money((data.money * part) / 100, data.coin)}
              oninput={(value) => (share = value)}
            />
            {#if mine && share !== null && Math.round(share) !== Math.round(data.split.equipment)}
              <Button
                busy={world.busy}
                onclick={async () => {
                  await world.deal({ world: "equipment", share: Math.round(part * 10) }, m.applied);
                  share = null;
                }}
              >
                {m.apply}
              </Button>
            {/if}
            {#if data.war > 0}<KeyValues
                height={30}
                rows={[{ label: m.war, value: f.money(data.war, data.coin), tone: "critical" }]}
              />{/if}
          </Card>
        </div>
        <div class="three">
          <Card>
            <CardTitle title={m.programs}>
              {#if mine && offered(data).length}
                <Button
                  size="small"
                  onclick={() => ((asking = "program"), (program = String(offered(data)[0]!.number)))}
                >
                  {m.begin}
                </Button>
              {/if}
            </CardTitle>
            {#each data.programs as one (one.kind)}
              <div class="program">
                <Meter
                  label={said(programOf(one.kind))}
                  value={one.done}
                  text={one.late > 2
                    ? fill(m.late, { date: asDate(one.ready).getUTCFullYear() })
                    : String(asDate(one.ready).getUTCFullYear())}
                  tone={one.late > 2 ? "critical" : one.done > 60 ? "positive" : "warning"}
                />
                {#if mine}<Button
                    size="small"
                    variant="quiet"
                    busy={world.busy}
                    onclick={() => world.deal({ world: "cancel", kind: one.kind }, m.cancelled)}
                  >
                    {m.cancel}
                  </Button>{/if}
              </div>
            {:else}<p class="t-detail muted">{m.noPrograms}</p>{/each}
            <p class="t-caption muted push">{fill(m.programNote, { share: f.percent(data.free) })}</p>
          </Card>
          <Card>
            <CardTitle title={m.command} />
            {#if data.minister}
              <PersonRow
                person={portrait(data.minister.person)}
                name={data.minister.person.name}
                role={m.minister}
                state={fill(m.loyal, { value: f.number(data.minister.loyalty) })}
                tone={levelTone(data.minister.loyalty)}
              />
            {/if}
            {#if data.commanders}
              <Rows items={data.commanders} label={m.command} tall>
                {#snippet row(one, at)}
                  <PersonRow
                    person={portrait(one.person)}
                    name={one.person.name}
                    role={m.commanders[at]!}
                    state={fill(m.loyal, { value: f.number(one.loyal) })}
                    tone={levelTone(one.loyal)}
                  />
                {/snippet}
              </Rows>
            {:else}<p class="t-detail muted">{m.noCommand}</p>{/if}
          </Card>
          <Card>
            <CardTitle title={m.people} />
            <KeyValues
              height={32}
              rows={[
                { label: m.reserve, value: people(data.reserve) },
                { label: m.service, value: people(data.recruits) },
                { label: m.call, value: f.plural(m.days, data.daysToCall), tone: "warning" },
                { label: m.industry, value: f.money(data.industry, data.coin) },
                { label: m.guard, value: f.percent(data.guard), tone: levelTone(data.guard) },
                ...(data.called ? [{ label: m.calledNow, value: people(data.called), tone: "critical" as const }] : []),
              ]}
            />
            <p class="t-caption muted">{m.services[data.service]}</p>
            {#if mine}
              <div class="acts">
                <Button onclick={() => ((asking = "service"), (level = String(data.service)))}>
                  {m.changeService}
                </Button>
                <Button variant="quiet" onclick={() => (asking = "mobilize")}>{m.mobilize}</Button>
              </div>
            {/if}
          </Card>
        </div>
        <p class="t-caption muted">{m.known}</p>
      </div>
    </div>
    <Dialog
      open={asking !== null}
      title={asking === "service" ? m.changeService : asking === "mobilize" ? m.mobilize : m.begin}
      onclose={() => (asking = null)}
    >
      {#if asking === "service"}
        <Select
          label={m.changeService}
          options={m.services.map((label, at) => ({ value: String(at), label }))}
          value={level}
          onchange={(value) => (level = value)}
        />
        <p class="t-base body">{m.serviceText}</p>
      {:else if asking === "mobilize"}
        <Slider
          label={m.howMany}
          min={1_000}
          max={Math.max(2_000, data.reserve)}
          step={1_000}
          value={Math.min(called, Math.max(2_000, data.reserve))}
          text={people(Math.min(called, data.reserve))}
          oninput={(value) => (called = value)}
        />
        <p class="t-base body">{m.mobilizeText}</p>
      {:else}
        <Select
          label={m.programs}
          options={offered(data).map((one) => ({ value: String(one.number), label: said(one) }))}
          value={program}
          onchange={(value) => (program = value)}
        />
        <p class="t-base body">{fill(m.programNote, { share: f.percent(data.free) })}</p>
      {/if}
      {#snippet actions()}
        <Button onclick={() => (asking = null)}>{i18n.m.affairs.relations.keep}</Button>
        <Button
          variant="primary"
          busy={world.busy}
          onclick={async () => {
            const done =
              asking === "service"
                ? await world.deal({ world: "service", level: Number(level) }, m.serviceDone)
                : asking === "mobilize"
                  ? await world.deal({ world: "mobilize", people: Math.min(called, data.reserve) }, m.mobilized)
                  : await world.deal({ world: "program", kind: Number(program) }, m.began);
            if (done) asking = null;
          }}
        >
          {i18n.m.affairs.relations.sure}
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
    flex: 5 1 0;
    min-width: 0;
  }

  .title,
  .legend {
    position: absolute;
    left: 20px;
  }

  .title {
    top: 18px;
    max-width: 340px;
  }

  .legend {
    bottom: 16px;
  }

  .board {
    flex: 8 1 0;
    min-width: 0;
    padding: var(--space-16) var(--space-18);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
    border-left: 1px solid var(--line);
  }

  .board > :global(*) {
    flex-shrink: 0;
  }

  .three {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--gap-cards);
  }

  .two {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--gap-cards);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-12);
  }

  .ring {
    width: 44px;
    height: 44px;
    border: 2px solid;
    border-radius: var(--radius-pill);
    display: grid;
    place-items: center;
    flex: none;
  }

  .money {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-18);
  }

  .program {
    display: flex;
    align-items: end;
    gap: var(--space-10);
  }

  .program > :global(:first-child) {
    flex: 1;
  }

  .push {
    margin-top: auto;
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  @media (max-width: 1500px) {
    .three {
      grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    }
  }
</style>
