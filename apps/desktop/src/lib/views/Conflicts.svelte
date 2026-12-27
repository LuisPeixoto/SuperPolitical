<script lang="ts">
  import type { ConflictsDetails, DisputeLine } from "../engine/affairs.ts";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap, { type Mark } from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import CauseChain from "../ui/CauseChain.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import { blocName, conflictOf, disputeOf, noteOf, riskTones, said, where } from "../world/affairs.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { story } from "../world/news.ts";
  import { date, people } from "../world/text.ts";

  /** Tensions and conflicts, how each one was built, and what can still be done about it (DEF-02, DEF-03, DEF-08, DEF-09, GEO-07). */
  let { number = null }: { number?: number | null } = $props();
  const m = $derived(i18n.m.affairs.conflicts);
  const f = $derived(format());
  let data = $state.raw<ConflictsDetails | null>(null);
  let declaring = $state(false);
  const followAll = follow<ConflictsDetails>((found) => (data = found));
  $effect(() => {
    void [game.month, power.changed];
    const asked = { country: game.subject, number };
    followAll(JSON.stringify(asked), () => ask("conflicts", asked));
  });
  const open = (one: DisputeLine) => one.fight !== null;
  const marks = (list: DisputeLine[]): Mark[] =>
    list
      .filter((one) => one.at)
      .slice(0, 14)
      .map((one) => ({
        key: one.number,
        longitude: one.at![0],
        latitude: one.at![1],
        icon: open(one) ? (conflictOf(one.fight!.kind)?.icon ?? "defense") : (disputeOf(one.kind)?.icon ?? "alert"),
        tone: open(one) ? "critical" : "warning",
        label: `${said(open(one) ? conflictOf(one.fight!.kind) : disputeOf(one.kind))}, ${where(one)}`,
        onopen: () => (location.hash = `/conflicts/${one.number}`),
      }));
</script>

{#if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else}
  {const shown = $derived(data.shown)}
  {const mine = $derived(world.governs(data.place.id))}
  <div class="main">
    <div class="stage">
      <WorldMap label={m.title} mine={data.place.id} tones={new Map()} marks={marks(data.list)} />
      <div class="title">
        <Panel kind="float">
          <h1 class="t-title">{m.title}</h1>
          <span class="t-caption muted">{fill(m.sub, { year: asDate(game.day ?? 0).getUTCFullYear() })}</span>
          <CountryPicker />
        </Panel>
      </div>
      <div class="legend">
        <Panel kind="float">
          <Legend
            items={[
              { label: m.open, tone: "critical" },
              { label: m.tense, tone: "warning" },
            ]}
          />
        </Panel>
      </div>
    </div>
    <div class="list">
      {#if data.list.length}
        <Table
          label={m.tense}
          height={264}
          rows={data.list}
          id={(row: DisputeLine) => String(row.number)}
          onopen={(row: DisputeLine) => (location.hash = `/conflicts/${row.number}`)}
          columns={[
            { key: "where", label: m.where, width: 34, text: (row: DisputeLine) => where(row) },
            {
              key: "kind",
              label: m.kind,
              width: 26,
              text: (row: DisputeLine) => said(row.fight ? conflictOf(row.fight.kind) : disputeOf(row.kind)),
            },
            {
              key: "began",
              label: m.began,
              width: 26,
              text: (row: DisputeLine) =>
                `${said(disputeOf(row.kind)).toLocaleLowerCase(i18n.language)}, ${f.monthShort(asDate(row.since))}`,
            },
            {
              key: "risk",
              label: m.risk,
              width: 14,
              align: "right",
              text: (row: DisputeLine) => m.risks[row.risk]!,
              tone: (row: DisputeLine) => riskTones[row.risk]!,
              sort: (row: DisputeLine) => row.tension,
            },
          ]}
        />
      {:else}<EmptyState title={m.none} text={m.noneText} icon="diplomacy" />{/if}
    </div>
  </div>
  <Panel width={500} label={shown ? where(shown) : m.title}>
    {#if shown}
      <CardTitle title={fill(m.how, { where: where(shown) })}>
        {#if shown.fight}<Button variant="primary" href="#/conflict/{shown.fight.number}">{m.openIt}</Button>{/if}
      </CardTitle>
      <CauseChain
        label={m.how}
        causes={(data.story.length > 5 ? [data.story[0]!, ...data.story.slice(-4)] : data.story).map((event) => {
          const { title, icon, tone } = story(event);
          return { text: title, icon, tone };
        })}
      />
      <p class="t-detail body">{noteOf(disputeOf(shown.kind))}</p>
      <Meter
        label={m.tension}
        value={shown.tension}
        text={fill(m.of, { value: f.number(shown.tension) })}
        tone={shown.tension > 60 ? "critical" : "warning"}
      />
      <CardTitle title={m.can} />
      {#if mine && shown.mine}
        {#if !shown.inside}
          <ItemRow title={m.toUn} text={f.plural(m.toUnText, shown.ways.friends)}>
            <Button
              size="small"
              busy={world.busy}
              onclick={() => world.deal({ world: "dispute", dispute: shown.number, how: 0 }, m.did)}
            >
              {i18n.m.affairs.relations.sure}
            </Button>
          </ItemRow>
        {/if}
        <ItemRow
          title={shown.inside ? m.shareInside : m.shareIt}
          text={shown.inside ? undefined : m.shareText}
          tag={f.percent(shown.ways.share ?? 0)}
          tone="positive"
        >
          <Button
            size="small"
            busy={world.busy}
            onclick={() => world.deal({ world: "dispute", dispute: shown.number, how: 1 }, m.did)}
          >
            {i18n.m.affairs.relations.sure}
          </Button>
        </ItemRow>
        {#if shown.ways.mediator}
          <ItemRow title={fill(m.mediator, { place: game.name(shown.ways.mediator) })} text={m.mediatorText}>
            <Button
              size="small"
              disabled={shown.mediator !== null}
              busy={world.busy}
              onclick={() => world.deal({ world: "dispute", dispute: shown.number, how: 2 }, m.did)}
            >
              {i18n.m.affairs.relations.sure}
            </Button>
          </ItemRow>
        {/if}
        <ItemRow title={m.press} text={m.pressText}>
          <Button
            size="small"
            busy={world.busy}
            onclick={() => world.deal({ world: "dispute", dispute: shown.number, how: 3 }, m.did)}
          >
            {i18n.m.affairs.relations.sure}
          </Button>
        </ItemRow>
        {#if !shown.inside && shown.tension >= 60 && !shown.fight}
          <Button variant="danger" onclick={() => (declaring = true)}>
            {shown.ways.force === 1 ? m.declare : m.block}
          </Button>
        {/if}
      {:else if mine && shown.ways.trusted}
        <ItemRow title={m.helpTalk} text={m.helpTalkText}>
          <Button
            size="small"
            disabled={shown.mediator?.id === data.place.id}
            busy={world.busy}
            onclick={() => world.deal({ world: "mediate", dispute: shown.number }, m.did)}
          >
            {i18n.m.affairs.relations.sure}
          </Button>
        </ItemRow>
      {:else}<p class="t-detail muted">{m.watch}</p>{/if}
    {/if}
    {const mission = $derived(data.missions.find((one) => one.conflict === shown?.conflict) ?? data.missions[0])}
    {#if mission}
      <CardTitle title={fill(m.mission, { place: game.name(mission.place) })}>
        <Tag text={blocName(mission.bloc)} tone="party-1" />
      </CardTitle>
      <div class="figures">
        <Figure label={m.soldiers} value={people(mission.people)} />
        <Figure label={m.countries} value={f.number(mission.countries)} />
        <Figure label={m.cost} value={f.money(mission.monthly, "USD")} />
        <Figure label={m.lost} value={f.number(mission.dead)} valueTone="critical" />
      </div>
      <p class="t-detail muted">{m.until}: {date(mission.until)}</p>
      {#if mine && mission.mine === null}
        <div class="acts">
          <Button
            busy={world.busy}
            onclick={() => world.deal({ world: "troops", mission: mission.number, people: 1200 }, m.did)}
          >
            {i18n.m.affairs.organizations.send}
          </Button>
          <Button
            variant="soft"
            busy={world.busy}
            onclick={() => world.deal({ world: "troops", mission: mission.number, people: 0 }, m.did)}
          >
            {i18n.m.affairs.organizations.doctors}
          </Button>
        </div>
      {/if}
    {:else}<p class="t-detail muted">{m.noMission}</p>{/if}
    <CardTitle title={m.lands} />
    {#each data.controls.slice(0, 4) as one (one.region.id)}
      <ItemRow
        title={one.by
          ? fill(m.taken, { region: one.region.name, by: game.name(one.by) })
          : fill(m.newState, { name: one.name })}
        text={f.plural(m.accept, one.accepted)}
      >
        {#if mine && one.from.id !== data.place.id}
          <Button
            size="small"
            busy={world.busy}
            onclick={() => world.deal({ world: "recognize", region: one.region.id, yes: !one.mine }, m.recognized)}
          >
            {one.mine ? m.unrecognize : m.recognize}
          </Button>
        {/if}
      </ItemRow>
    {:else}<p class="t-detail muted">{m.noLands}</p>{/each}
  </Panel>
  <Dialog open={declaring} title={shown?.ways.force === 1 ? m.declare : m.block} onclose={() => (declaring = false)}>
    <p class="t-base body">{shown?.ways.force === 1 ? m.declareText : m.blockText}</p>
    {#snippet actions()}
      <Button onclick={() => (declaring = false)}>{i18n.m.affairs.relations.keep}</Button>
      <Button
        variant="danger"
        busy={world.busy}
        onclick={async () => {
          if (shown && (await world.deal({ world: "war", dispute: shown.number }, m.did))) {
            declaring = false;
            location.hash = "/conflict";
          }
        }}
      >
        {m.declare}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 1;
    min-height: 220px;
  }

  .title,
  .legend {
    position: absolute;
    left: 20px;
  }

  .title {
    top: 18px;
    max-width: 380px;
  }

  .legend {
    bottom: 16px;
  }

  .list {
    flex: none;
    padding: var(--space-12) var(--space-20);
    border-top: 1px solid var(--line);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(4, auto);
    justify-content: space-between;
    gap: var(--space-16);
  }

  .acts {
    display: flex;
    gap: var(--space-8);
  }
</style>
