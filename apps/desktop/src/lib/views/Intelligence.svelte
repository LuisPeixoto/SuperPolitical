<script lang="ts">
  import { likely } from "../world/likely.svelte.ts";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { ReportInfo } from "../engine/institutions.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import { bodyName } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Meter from "../ui/Meter.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { levelTone } from "../world/affairs.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import Figures from "../world/Figures.svelte";
  import { goalName, guardName, told } from "../world/institutions.ts";
  import { date, people, portrait } from "../world/text.ts";

  /** What the service knows and how surely, what it does abroad and what it protects (DEF-07, DEF-11, DEF-12, DEF-13). */
  const m = $derived(i18n.m.institutions.intelligence);
  const f = $derived(format());
  let open = $state(false);
  let target = $state("");
  let goal = $state(0);
  let money = $state<number | null>(null);
  let plan = $state.raw<{ cost: number; chance: number } | null>(null);
  const followPlan = follow<{ cost: number; chance: number }>((found) => (plan = found));
  $effect(() => {
    if (!open || !target) return;
    const question = { target: Number(target), goal };
    followPlan(JSON.stringify(question), () => ask("plan", question));
  });
  const sure = (value: number): 0 | 1 | 2 => (value > 78 ? 2 : value > 45 ? 1 : 0);
  const shades: Tone[] = ["critical", "warning", "positive"];
  const level = (value: number): 0 | 1 | 2 => (value > 55 ? 2 : value > 28 ? 1 : 0);
  const danger: Tone[] = ["positive", "warning", "critical"];
  const line = (one: ReportInfo) =>
    fill(told(institutions.rules?.reports[one.kind]), {
      country: one.country ? game.name(one.country) : "",
      person: one.person?.name ?? "",
      body: one.kind === 3 ? bodyName(one.value) : "",
      target: guardName(one.value),
    });
  const detail = (one: ReportInfo) =>
    fill(m.details[one.kind] ?? "", { people: people(one.value), value: f.number(one.value) });
  const countries = $derived(
    (game.info?.countries ?? [])
      .map((one, id) => ({ value: String(id), label: game.name(one) }))
      .filter((one) => Number(one.value) !== game.home)
      .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
  );
  let later: ReturnType<typeof setTimeout> | undefined;
  function pay(value: number) {
    money = value;
    clearTimeout(later);
    later = setTimeout(() => void institutions.do({ watch: "service", money: value }), 400);
  }
</script>

<CountryView question="intelligence">
  {#snippet children(data)}
    {const service = $derived(data.service)}
    <Board>
      <ScreenTitle title={m.title} sub={m.sub}>
        <Figures>
          <Figure label={m.agents} value={f.number(data.agents)} />
          {#if service}
            <Figure label={m.operations} value={f.number(data.operations.length)} />
            <Figure
              label={m.leaks}
              value={f.number(service.leaks)}
              change={f.signed(service.leaks - service.before, 0)}
              changeTone={service.leaks > service.before ? "critical" : "muted"}
            />
          {/if}
          <Figure label={m.budget} value={f.money(data.budget, data.coin)} />
        </Figures>
        <CountryPicker />
      </ScreenTitle>
      <div class="top">
        <Card>
          <CardTitle title={m.reports} />
          {#if !service}<p class="t-base muted">{m.notMine}</p>
          {:else if service.reports.length}
            <Rows items={service.reports.slice(0, 7)} padding={12}>
              {#snippet row(one)}
                {const shade = $derived(shades[sure(one.sure)]!)}
                <a class="report" href="#/news/{one.event}">
                  <span class="ring" style:color={tone(shade)}>
                    <Icon name={institutions.rules?.reports[one.kind]?.icon ?? "alert"} size={20} />
                  </span>
                  <span class="words">
                    <strong class="t-row">{line(one)}</strong>
                    <span class="t-detail body">{detail(one)}</span>
                  </span>
                  <span class="mark">
                    <Tag text={fill(m.sure[sure(one.sure)]!, { value: f.percent(one.sure) })} tone={shade} />
                    <span class="t-caption muted">
                      {one.sources ? f.plural(m.sources, one.sources) : m.noSource}, {date(one.day)}
                    </span>
                  </span>
                </a>
              {/snippet}
            </Rows>
          {:else}<p class="t-base muted">{m.noReports}</p>{/if}
        </Card>
        <Card>
          <CardTitle title={m.map} />
          <div class="map">
            <WorldMap
              label={m.map}
              still
              mine={data.place.id}
              focus={{ kind: "country", id: data.place.id }}
              tones={new Map(
                (service?.reports ?? []).flatMap((one) =>
                  one.country && one.kind < 2 ? [[one.country.id, "critical" as Tone]] : [],
                ),
              )}
            />
          </div>
          {#each data.threats as value, at (at)}
            <Meter
              label={told(institutions.rules?.threats[at])}
              {value}
              text={m.levels[level(value)]!}
              tone={danger[level(value)]}
            />
          {/each}
        </Card>
      </div>
      <div class="three">
        <Card>
          <CardTitle title={m.abroad}>
            {#if service}<Button size="small" onclick={() => (open = true)}>{m.new}</Button>{/if}
          </CardTitle>
          {#if data.operations.length}
            <Table
              label={m.abroad}
              rows={data.operations}
              id={(row) => String(row.number)}
              rowHeight={42}
              columns={[
                { key: "name", label: m.name, width: 20, text: (row) => institutions.rules?.names[row.name] ?? "" },
                {
                  key: "target",
                  label: m.target,
                  width: 40,
                  text: (row) => fill(m.knownLine, { country: game.name(row.target), goal: goalName(row.goal) }),
                },
                { key: "cost", label: m.cost, width: 22, align: "right", text: (row) => f.money(row.cost, data.coin) },
                {
                  key: "chance",
                  label: m.success,
                  width: 18,
                  align: "right",
                  text: (row) => likely(row.chance),
                  tone: (row) => levelTone(row.chance),
                },
              ]}
            />
            <div class="answers">
              {#each data.operations.slice(0, 3) as one (one.number)}
                <Button
                  size="small"
                  busy={institutions.busy}
                  onclick={() => institutions.do({ watch: "callBack", number: one.number }, m.stopped)}
                >
                  {m.stop}: {institutions.rules?.names[one.name]}
                </Button>
              {/each}
            </div>
          {:else}<p class="t-base muted">{m.noOps}</p>{/if}
          <p class="t-detail warn">{m.warn}</p>
          {#if service?.known.length}
            <CardTitle title={m.known} small />
            {#each service.known as one (`${one.place.id} ${one.goal}`)}
              <p class="t-base">{fill(m.knownLine, { country: game.name(one.place), goal: goalName(one.goal) })}</p>
            {/each}
          {/if}
        </Card>
        <Card>
          <CardTitle title={m.guard} />
          {#each data.guard as value, at (at)}
            <Meter label={guardName(at)} {value} text={f.percent(value)} tone={levelTone(value)} />
          {/each}
          {#if service}
            <Slider
              label={m.money}
              value={money ?? data.money}
              min={2}
              max={60}
              text={f.percent((money ?? data.money) / 10, 1)}
              oninput={pay}
            />
            {#if service.suspect}
              <ItemRow title={m.suspect} text={service.suspect.name} tag={service.watched ? m.watched : undefined}>
                {#if !service.watched}<Button
                    size="small"
                    busy={institutions.busy}
                    onclick={() => institutions.do({ watch: "watch" }, m.watching)}
                  >
                    {m.watch}
                  </Button>{/if}
              </ItemRow>
            {:else}<p class="t-detail muted">{m.noSuspect}</p>{/if}
          {/if}
        </Card>
        {#if service}
          <Card>
            <CardTitle title={m.chief} />
            <PersonRow
              person={portrait(service.director)}
              name={service.director.name}
              role={m.role}
              state={fill(m.loyalty, { value: f.number(service.loyalty) })}
              tone={levelTone(service.loyalty)}
            />
            <div>
              <Button
                size="small"
                busy={institutions.busy}
                onclick={() => institutions.do({ watch: "newDirector" }, m.changed)}
              >
                {m.change}
              </Button>
            </div>
            <ItemRow
              title={m.opposition}
              text={m.oppositionText}
              tag={service.illegal ? m.doing : undefined}
              tone="critical"
            >
              {#if !service.illegal}<Button
                  size="small"
                  variant="danger"
                  busy={institutions.busy}
                  onclick={() => institutions.do({ watch: "watchOpposition" }, m.did)}
                >
                  {m.doIt}
                </Button>{/if}
            </ItemRow>
            {#if service.friend}
              <ItemRow title={fill(m.friend, { country: game.name(service.friend.place) })} text={m.friendText}>
                <Button
                  size="small"
                  busy={institutions.busy}
                  onclick={() => institutions.do({ watch: "share", accept: true })}
                >
                  {m.accept}
                </Button>
              </ItemRow>
            {:else if service.sharing}
              <p class="t-base body">{fill(m.sharing, { country: game.name(service.sharing) })}</p>
            {/if}
          </Card>
        {/if}
      </div>
    </Board>
    <Dialog {open} title={m.abroad} onclose={() => (open = false)}>
      <Select
        label={m.target}
        options={[{ value: "", label: i18n.m.lives.free.nothing }, ...countries]}
        value={target}
        onchange={(value) => (target = value)}
      />
      <Select
        label={m.goal}
        options={(institutions.rules?.goals ?? []).map((one, at) => ({ value: String(at), label: told(one) }))}
        value={String(goal)}
        onchange={(value) => (goal = Number(value))}
      />
      {#if plan && target}
        <p class="t-base body">
          {fill(m.plan, { money: f.money(plan.cost, data.coin), chance: likely(plan.chance) })}
        </p>
      {/if}
      <p class="t-detail warn">{m.warn}</p>
      {#snippet actions()}
        <Button
          variant="primary"
          disabled={!target}
          busy={institutions.busy}
          onclick={async () => {
            if (await institutions.do({ watch: "operate", target: Number(target), goal }, m.began)) open = false;
          }}
        >
          {m.begin}
        </Button>
      {/snippet}
    </Dialog>
  {/snippet}
</CountryView>

<style>
  .top {
    display: grid;
    grid-template-columns: minmax(0, 6fr) minmax(0, 4fr);
    gap: var(--gap-cards);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }

  .map {
    height: 260px;
    border-radius: var(--radius-nav);
    overflow: hidden;
    position: relative;
  }

  .report {
    display: flex;
    align-items: center;
    gap: var(--space-14);
    color: inherit;
    text-decoration: none;
  }

  .report:hover {
    background: var(--raised);
  }

  .ring {
    flex: none;
    width: 42px;
    height: 42px;
    display: grid;
    place-items: center;
    border: 1px solid currentColor;
    border-radius: var(--radius-pill);
  }

  .words,
  .mark {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-width: 0;
  }

  .words {
    flex: 1;
  }

  .mark {
    flex: none;
    align-items: flex-end;
  }

  .answers {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .warn {
    color: var(--warning);
  }
</style>
