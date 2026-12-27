<script lang="ts">
  import Hemicycle from "../charts/Hemicycle.svelte";
  import type { OrganizationsDetails } from "../engine/affairs.ts";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Rows from "../ui/Rows.svelte";

  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { blocName, blocOf, levelTone, motionOf, noteOf, said } from "../world/affairs.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { date, people, portrait } from "../world/text.ts";

  /** The ten organizations, each with its real rule, and what they are voting now (GEO-05, DEF-09). */
  let { bloc = null }: { bloc?: number | null } = $props();
  const m = $derived(i18n.m.affairs.organizations);
  const f = $derived(format());
  let data = $state.raw<OrganizationsDetails | null>(null);
  let motion = $state<number | null>(null);
  let proposing = $state(false);
  let leaving = $state(false);
  let kind = $state("");
  let about = $state("");
  const chosen = $derived(bloc ?? 1);
  const followAll = follow<OrganizationsDetails>((found) => (data = found));
  $effect(() => {
    void [game.month, power.changed, game.day];
    const asked = { country: game.subject, bloc: chosen, motion };
    followAll(JSON.stringify(asked), () => ask("organizations", asked));
  });
  type Close = NonNullable<OrganizationsDetails["motion"]>["close"][number];
  const sub = (one: OrganizationsDetails["list"][number]) =>
    `${one.inside ? "" : `${m.outside}, `}${f.plural(m.members, one.members)}${
      one.chair
        ? `, ${m.chairs}`
        : one.share > 0 && [7, 8].includes(one.number)
          ? `, ${fill(m.share, { value: f.percent(one.share, 1) })}`
          : ""
    }`;
  /** On the map: how each member votes, or who is a member. */
  const tones = $derived(
    new Map<number, Tone>(
      data?.motion
        ? data.motion.stands.map(([id, vote]) => [id, vote > 0 ? "positive" : vote < 0 ? "critical" : "warning"])
        : (data?.members ?? []).map((one) => [one.id, "positive"]),
    ),
  );
  function standing(one: NonNullable<OrganizationsDetails["motion"]>): string {
    if (!one.open)
      return one.passes ? m.passed : one.stopped ? fill(m.vetoed, { place: game.name(one.stopped) }) : m.failed;
    const days = f.plural(m.days, Math.max(0, one.due - (game.day ?? one.due)));
    if (one.stopped) return fill(m.stopped, { place: game.name(one.stopped), days });
    return one.passes || one.votes[0] >= one.needed
      ? fill(m.enough, { days })
      : fill(m.missing, { count: one.needed - one.votes[0], days });
  }
  const offered = $derived((world.rules?.motions ?? []).filter((one) => blocOf(chosen)?.motions.includes(one.id)));
  /** What has to be about somebody. */
  const needs = ["statement", "mission", "sanctions", "aid", "loan", "project", "case"];
  const needy = $derived(needs.includes(motionOf(Number(kind))?.id ?? ""));
</script>

{#if !data || data.bloc !== chosen}
  <div class="alone"><Loading lines={8} /></div>
{:else}
  {const mine = $derived(world.governs(data.place.id))}
  {const own = $derived(data.list.find((one) => one.number === chosen))}
  {const shown = $derived(data.motion)}
  <Panel edge="right" width={260} label={m.title}>
    <CardTitle title={m.title} />
    <CountryPicker />
    <nav aria-label={m.title}>
      {#each data.list as one (one.number)}
        <a
          href="#/organizations/{one.number}"
          aria-current={one.number === chosen ? "page" : undefined}
          onclick={() => (motion = null)}
        >
          <span class="words">
            <strong class="t-row">{blocName(one.number)}</strong>
            <span class="t-caption muted">{sub(one)}</span>
          </span>
          <strong class="t-row" style:color={tone(one.chair ? "you" : levelTone(one.influence))}>
            {one.influence}
          </strong>
        </a>
      {/each}
    </nav>
    <p class="t-caption muted">{fill(m.influence, { place: game.name(data.place) })}</p>
  </Panel>
  <div class="middle">
    <div class="stage">
      <WorldMap label={said(blocOf(chosen))} mine={data.place.id} {tones} />
      <div class="title">
        <Panel kind="float">
          <span class="t-caption muted">{said(blocOf(chosen))}</span>
          <h1 class="t-title">{shown ? said(motionOf(shown.kind)) : m.none}</h1>
          {#if shown}
            <span class="t-caption muted">
              {fill(m.byNeeds, { place: game.name(shown.by), count: shown.needed })}{shown.about
                ? `, ${fill(m.about, { place: game.name(shown.about) })}`
                : ""}
            </span>
          {/if}
        </Panel>
      </div>
      <div class="legend">
        <Panel kind="float">
          <Legend
            items={shown
              ? [
                  { label: m.yes, tone: "positive" },
                  { label: m.no, tone: "critical" },
                  { label: m.abstain, tone: "warning" },
                  { label: game.name(data.place), tone: "you" },
                ]
              : [
                  { label: f.plural(m.members, data.members.length), tone: "positive" },
                  { label: game.name(data.place), tone: "you" },
                ]}
          />
        </Panel>
      </div>
    </div>
    <div class="below">
      {#if shown}
        <Card>
          <Hemicycle
            label={said(motionOf(shown.kind))}
            rows={shown.stands.length > 60 ? 7 : shown.stands.length > 20 ? 3 : 1}
            seat={6}
            inner={96}
            outer={190}
            parts={[
              { value: shown.votes[0], tone: "positive", label: `${m.yes} ${shown.votes[0]}` },
              { value: shown.votes[1], tone: "warning", label: `${m.abstain} ${shown.votes[1]}` },
              { value: shown.votes[2], tone: "critical", label: `${m.no} ${shown.votes[2]}` },
            ]}
          />
          <p class="counts t-row">
            <span style:color={tone("positive")}>{m.yes} {shown.votes[0]}</span>
            <span style:color={tone("warning")}>{m.abstain} {shown.votes[1]}</span>
            <span style:color={tone("critical")}>{m.no} {shown.votes[2]}</span>
          </p>
          <p class="t-detail muted center">{standing(shown)}</p>
          {#if mine && own?.inside && shown.open}
            <Chips
              label={m.yourVote}
              options={[
                { value: "1", label: m.yes },
                { value: "2", label: m.abstain },
                { value: "3", label: m.no },
              ]}
              value={shown.by.id === data.place.id ? "1" : String(shown.mine || "")}
              onchange={(vote) => world.deal({ world: "ballot", motion: shown.number, vote: Number(vote) }, m.voted)}
            />
          {/if}
        </Card>
        <Card>
          <CardTitle title={m.change} />
          <p class="t-detail muted">{noteOf(motionOf(shown.kind))}</p>
          {#if shown.open && shown.close.length}
            <Table
              label={m.change}
              rows={shown.close}
              id={(row: Close) => String(row.place.id)}
              columns={[
                { key: "name", label: m.country, width: 34, text: (row: Close) => game.name(row.place) },
                { key: "wants", label: m.wants, width: 40, text: (row: Close) => m.prices[row.wants] ?? row.wants },
                {
                  key: "effect",
                  label: m.effect,
                  width: 26,
                  align: "right",
                  text: (row: Close) => (row.turns ? f.plural(m.votes, 1) : m.closer),
                  tone: (row: Close) => (row.turns ? "positive" : "muted"),
                },
              ]}
            />
            {#if mine && own?.inside}
              <div class="acts">
                {#if shown.by.id === data.place.id}
                  <Button
                    disabled={shown.softer >= 3}
                    busy={world.busy}
                    onclick={() => world.deal({ world: "soften", motion: shown.number }, m.softened)}
                  >
                    {m.soften}
                  </Button>
                {/if}
                <Button
                  variant="primary"
                  title={game.name(shown.close[0]!.place)}
                  busy={world.busy}
                  onclick={() =>
                    world.deal(
                      { world: "campaign", motion: shown.number, country: shown.close[0]!.place.id },
                      m.campaigned,
                    )}
                >
                  {m.campaign}
                </Button>
              </div>
            {/if}
          {:else}<p class="t-detail muted">{shown.open ? m.noChange : standing(shown)}</p>{/if}
        </Card>
      {:else}<Card><EmptyState title={m.none} text={m.noneText} icon="laws" /></Card>{/if}
    </div>
  </div>
  <Panel width={320} label={m.inside}>
    <CardTitle title={m.inside} />
    {#if data.minister}
      <PersonRow person={portrait(data.minister.person)} name={data.minister.person.name} role={m.minister} />
    {/if}
    <p class="t-detail body">
      {m.rules[blocOf(chosen)?.rule ?? "twoThirds"]}
      {blocOf(chosen)?.veto.length ? m.veto : ""}
    </p>
    <CardTitle title={m.missions} small />
    {#each data.missions as one (one.number)}
      <ItemRow
        title={fill(m.missionIn, { place: game.name(one.place) })}
        text={one.mine === null
          ? fill(m.missionText, { people: people(one.people), countries: one.countries, date: date(one.until) })
          : fill(m.joined, { people: people(one.mine) })}
      />
      {#if mine && own?.inside && one.mine === null}
        <div class="acts">
          <Button
            size="small"
            busy={world.busy}
            onclick={() => world.deal({ world: "troops", mission: one.number, people: 0 }, m.sent)}
          >
            {m.doctors}
          </Button>
          <Button
            size="small"
            variant="soft"
            busy={world.busy}
            onclick={() => world.deal({ world: "troops", mission: one.number, people: 1200 }, m.sent)}
          >
            {m.send}
          </Button>
        </div>
      {/if}
    {:else}<p class="t-detail muted">{m.noMissions}</p>{/each}
    {#if data.motions.length > 1}
      <CardTitle title={m.past} small />
      <Rows
        items={data.motions.filter((one) => one.number !== shown?.number).slice(0, 5)}
        label={m.past}
        padding={6}
        tall
      >
        {#snippet row(one)}
          <button type="button" class="old" onclick={() => (motion = one.number)}>
            <span class="t-detail">{said(motionOf(one.kind))}</span>
            <Tag
              text={one.open ? i18n.m.affairs.conflict.votes : one.passes ? m.passed : m.failed}
              tone={one.open ? "party-1" : one.passes ? "positive" : "critical"}
            />
          </button>
        {/snippet}
      </Rows>
    {/if}
    <div>
      <KeyValues
        height={32}
        rows={[
          { label: m.chair, value: game.name(data.chair) },
          { label: m.pays, value: own?.inside ? f.money(own.quota, "USD") : i18n.m.power.noOne },
          { label: m.money, value: f.money(data.money, "USD") },
        ]}
      />
    </div>
    <p class="t-caption muted">{m.paysNote}</p>
    {#if mine}
      <div class="push">
        {#if own?.inside}
          <Button
            full
            variant="primary"
            onclick={() => ((proposing = true), (kind = String(offered[0]?.number ?? "")), (about = ""))}
          >
            {m.propose}
          </Button>
          {#if chosen !== 1}<Button full variant="quiet" onclick={() => (leaving = true)}>{m.quit}</Button>{/if}
        {:else}
          <Button full busy={world.busy} onclick={() => world.deal({ world: "enter", bloc: chosen }, m.joinedNow)}>
            {m.join}
          </Button>
        {/if}
      </div>
    {/if}
  </Panel>
  <Dialog open={proposing} title={m.propose} onclose={() => (proposing = false)}>
    <Select
      label={m.what}
      options={offered.map((one) => ({ value: String(one.number), label: said(one) }))}
      value={kind}
      onchange={(value) => (kind = value)}
    />
    <p class="t-base body">{noteOf(motionOf(Number(kind)))}</p>
    {#if needy}
      <Select
        label={m.whom}
        options={[
          { value: "", label: m.nobody },
          ...data.about.map((one) => ({ value: String(one.place.id), label: game.name(one.place) })),
          ...(["loan", "project", "aid", "case", "sanctions"].includes(motionOf(Number(kind))?.id ?? "")
            ? data.members
                .filter((one) => one.id !== data!.place.id && !data!.about.some((line) => line.place.id === one.id))
                .map((one) => ({ value: String(one.id), label: game.name(one) }))
                .sort((a, b) => a.label.localeCompare(b.label, i18n.language))
            : []),
        ]}
        value={about}
        onchange={(value) => (about = value)}
      />
    {/if}
    {#snippet actions()}
      <Button onclick={() => (proposing = false)}>{i18n.m.affairs.relations.keep}</Button>
      <Button
        variant="primary"
        disabled={needy && about === ""}
        busy={world.busy}
        onclick={async () => {
          const sent = await world.deal(
            { world: "motion", bloc: chosen, kind: Number(kind), about: about === "" ? null : Number(about) },
            m.proposed,
          );
          if (sent) [proposing, motion] = [false, null];
        }}
      >
        {m.propose}
      </Button>
    {/snippet}
  </Dialog>
  <Dialog open={leaving} title={m.quit} onclose={() => (leaving = false)}>
    <p class="t-base body">{m.quitText}</p>
    {#snippet actions()}
      <Button onclick={() => (leaving = false)}>{i18n.m.affairs.relations.keep}</Button>
      <Button
        variant="danger"
        busy={world.busy}
        onclick={async () => {
          if (await world.deal({ world: "exit", bloc: chosen }, m.quitNow)) leaving = false;
        }}
      >
        {m.quit}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  nav a {
    display: flex;
    align-items: center;
    gap: var(--space-10);
    padding: var(--space-8) var(--space-12);
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
    text-decoration: none;
  }

  nav a[aria-current] {
    background: var(--raised);
    border-color: var(--ink);
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .middle {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    overflow-y: auto;
  }

  .stage {
    position: relative;
    flex: 1 0 220px;
  }

  .title,
  .legend {
    position: absolute;
    left: 20px;
    pointer-events: none;
  }

  .title {
    top: 18px;
    right: 20px;
    display: flex;
  }

  .title :global(.float) {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .legend {
    bottom: 16px;
  }

  .below {
    flex: none;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--gap-cards);
    padding: var(--space-16) var(--space-18);
    border-top: 1px solid var(--line);
  }

  .counts {
    display: flex;
    justify-content: center;
    gap: var(--space-18);
  }

  .center {
    text-align: center;
  }

  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .old {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-10);
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }

  .push {
    margin-top: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }
</style>
