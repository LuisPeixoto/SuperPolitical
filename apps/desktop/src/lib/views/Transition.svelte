<script lang="ts">
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { ask } from "../engine/client.ts";
  import type { GovernmentDetails } from "../engine/government.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { bodyName, lawName, partyName, power, said } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Figure from "../ui/Figure.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import PortraitCard from "../ui/PortraitCard.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Tag from "../ui/Tag.svelte";
  import Figures from "../world/Figures.svelte";
  import { officeOf } from "../world/news.ts";
  import { markTone } from "../world/power.ts";
  import { date, portrait } from "../world/text.ts";

  /** The days between the vote and the office: who will govern with the player and what comes first (ELE-11). */
  const m = $derived(i18n.m.votes.transition);
  const f = $derived(format());
  const me = $derived(race.career);
  const data = $derived(me?.transition);
  const icons: Record<string, string> = {
    civil: "government",
    finance: "economy",
    justice: "justice",
    health: "health",
    education: "education",
    social: "social",
    transport: "infrastructure",
    defence: "defense",
    foreign: "diplomacy",
    environment: "environment",
    farming: "trade",
    labour: "society",
    science: "statistics",
    housing: "social",
    planning: "works",
    relations: "politics",
  };
  let country = $state.raw<GovernmentDetails | null>(null);
  $effect(() => {
    void [game.month, power.changed];
    if (me) void ask("government", { country: me.country }).then((found) => (country = found));
  });
  /** The country has every ministry, and a city or a state five areas. */
  const bodies = $derived(
    data?.seat === 0
      ? (country?.ministries.map((post) => post.body) ?? [])
      : (power.rules?.bodies ?? [])
          .filter((one) => ["civil", "health", "education", "transport", "justice"].includes(one.id))
          .map((one) => one.number),
  );
  let looking = $state<number | null>(null);
  let law = $state("40");
  const laws = $derived(
    (power.rules?.laws ?? []).filter(
      (one) => one.level === (["nation", "", "region", "town"] as const)[data?.seat ?? 0],
    ),
  );
</script>

{#if !race.known}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data || !me}
  <div class="alone"><EmptyState main title={m.none} text={m.noneText} icon="government" /></div>
{:else}
  {const days = $derived(data.starts - (game.day ?? data.starts))}
  <Board>
    <ScreenTitle title={m.title} sub={fill(f.plural(m.sub, days), { date: date(data.starts) })}>
      <Figures>
        <Figure label={m.chosen} value={fill(m.ofPosts, { picked: data.picks.length, all: bodies.length })} />
        <Figure label={m.helps} value={f.percent(data.helps)} valueTone={markTone(data.helps)} />
      </Figures>
      <Button busy={race.busy} disabled={data.asked >= 3} onclick={() => race.step({ do: "askMore" }, m.moreDone)}>
        {m.more}
      </Button>
    </ScreenTitle>
    <div class="pair">
      <Card>
        <CardTitle title={m.leaves} />
        {#if data.leaves}
          <div class="who">
            <Portrait person={portrait(data.leaves)} name={data.leaves.name} shape="photo" size={110} height={130} />
            <div>
              <strong class="t-card-title">{data.leaves.name}</strong>
              <KeyValues
                height={34}
                rows={[
                  { label: m.reports, value: f.percent(data.helps), tone: markTone(data.helps) },
                  { label: m.asked, value: `${data.asked} / 3` },
                ]}
              />
            </div>
          </div>
        {:else}<p class="t-base muted">{m.nobody}</p>{/if}
      </Card>
      <Card>
        <CardTitle title={m.arrives} />
        <div class="who">
          <Portrait person={portrait(me.person)} name={me.person.name} shape="photo" size={110} height={130} />
          <div>
            <strong class="t-card-title">{me.person.name}</strong>
            <p class="t-base body">
              {officeOf(data.seat, true, me.person.female)}{data.share === null
                ? ""
                : `. ${fill(m.elected, { value: f.percent(data.share, 1) })}`}
            </p>
          </div>
        </div>
      </Card>
    </div>
    <div class="columns">
      <Card>
        <CardTitle title={m.build} note={m.buildNote} />
        <div class="posts">
          {#each bodies as body (body)}
            {const pick = $derived(data.picks.find((one) => one.body === body))}
            {#if pick}
              <PortraitCard person={portrait(pick.person)} name={pick.person.name} role={bodyName(body)} height={110}>
                <Tag
                  text={pick.party === null
                    ? i18n.m.cabinet.noParty
                    : partyName(country?.parties[pick.party]?.kind ?? null)}
                  tone={markTone(pick.skill)}
                />
              </PortraitCard>
            {:else}
              <button
                type="button"
                onclick={async () => {
                  if (data.names.some((one) => one.body === body) || (await race.step({ do: "lookFor", body })))
                    looking = body;
                }}
              >
                <Icon
                  name={icons[power.rules?.bodies.find((one) => one.number === body)?.id ?? ""] ?? "government"}
                  size={26}
                />
                <strong class="t-row">{bodyName(body)}</strong>
                <span class="t-caption muted">{m.look}</span>
              </button>
            {/if}
          {/each}
        </div>
      </Card>
      <div class="stack">
        {#if data.seat === 0 && country}
          <Card>
            <CardTitle title={m.allies} />
            <Rows
              items={[...country.parties]
                .filter((one) => one.seats[0] > 0 && one.at !== me.party)
                .sort((a, b) => b.seats[0] - a.seats[0])
                .slice(0, 5)}
              padding={6}
            >
              {#snippet row(one)}
                <ItemRow
                  title={partyName(one.kind)}
                  tag={f.plural(m.seats, one.seats[0])}
                  tone={data.picks.some((pick) => pick.party === one.at) ? "positive" : "muted"}
                />
              {/snippet}
            </Rows>
          </Card>
        {/if}
        <Card>
          <CardTitle title={m.first} />
          <p class="t-detail muted">{m.firstNote}</p>
          <Rows items={data.first} padding={6}>
            {#snippet row(number, at)}
              <ItemRow title={lawName(number)} text={fill(m.priority, { at: at + 1 })} tone="you">
                <Button size="small" onclick={() => race.step({ do: "priority", law: number, on: false })}>
                  {i18n.m.votes.campaign.unpromise}
                </Button>
              </ItemRow>
            {/snippet}
          </Rows>
          {#if data.first.length < 3}
            <Select
              label={m.addLaw}
              options={laws.map((one) => ({ value: String(one.number), label: said(one.name) }))}
              value={law}
              onchange={(value) => (law = value)}
            />
            <Button variant="soft" onclick={() => race.step({ do: "priority", law: Number(law), on: true })}>
              {m.add}
            </Button>
          {/if}
        </Card>
      </div>
    </div>
  </Board>
  <Dialog
    open={looking !== null}
    kind="sheet"
    title={fill(m.names, { body: bodyName(looking) })}
    onclose={() => (looking = null)}
  >
    <Rows items={data.names.filter((one) => one.body === looking)} padding={12} tall>
      {#snippet row(one)}
        <div class="candidate">
          <PersonRow
            person={portrait(one.person)}
            name={one.person.name}
            role={i18n.m.traits.professions[one.profession]![one.person.female ? 0 : 1]!}
            note={one.party === null
              ? i18n.m.ministries.technical
              : partyName(country?.parties[one.party]?.kind ?? null)}
          />
          <Meter
            small
            label={i18n.m.ministries.skill}
            value={one.skill}
            text={String(one.skill)}
            tone={markTone(one.skill)}
          />
          <Meter
            small
            label={i18n.m.ministries.loyalty}
            value={one.loyalty}
            text={String(one.loyalty)}
            tone={markTone(one.loyalty)}
          />
          <Meter
            small
            label={i18n.m.ministries.honest}
            value={one.honesty}
            text={String(one.honesty)}
            tone={markTone(one.honesty)}
          />
          <Button
            variant="soft"
            busy={race.busy}
            onclick={async () => {
              if (
                await race.step(
                  { do: "pick", body: one.body, person: one.person.id },
                  fill(m.picked, { name: one.person.name }),
                )
              )
                looking = null;
            }}
          >
            {m.choose}
          </Button>
        </div>
      {/snippet}
    </Rows>
    {#snippet actions()}<Button onclick={() => (looking = null)}>{i18n.m.ministries.keep}</Button>{/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    gap: var(--gap-cards);
  }

  .who {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-16);
  }

  .columns {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(280px, 1fr);
    gap: var(--gap-cards);
  }

  .stack,
  .candidate {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .candidate {
    gap: var(--space-8);
  }

  .posts {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: var(--space-10);
  }

  .posts button {
    min-height: 190px;
    border: 2px dashed var(--line-strong);
    border-radius: var(--radius-card);
    background: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-8);
    text-align: center;
  }

  .posts button:hover {
    background: var(--raised);
  }
</style>
