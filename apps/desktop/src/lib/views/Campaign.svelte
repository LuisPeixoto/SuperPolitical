<script lang="ts">
  import Ring from "../charts/Ring.svelte";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { partyName, power } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Swatches from "../ui/Swatches.svelte";
  import Switch from "../ui/Switch.svelte";
  import Tag from "../ui/Tag.svelte";
  import TextField from "../ui/TextField.svelte";
  import { tone as shade, type Tone } from "../ui/types.ts";
  import Figures from "../world/Figures.svelte";
  import { officeOf } from "../world/news.ts";
  import { markTone } from "../world/power.ts";
  import { date, portrait } from "../world/text.ts";
  import { pleases, told } from "../world/votes.ts";

  /** Everything a candidate decides: the ticket, the team, the week, the money, the promises and where to fight (ELE-06, ELE-07, ELE-12). */
  const m = $derived(i18n.m.votes.campaign);
  const f = $derived(format());
  const data = $derived(race.campaign);
  const rules = $derived(race.rules);
  const colors: Tone[] = ["you", "positive", "warning", "party-1", "party-2", "critical"];
  let slogan = $state<string | null>(null);
  let shares = $state<number[] | null>(null);
  let role = $state<number | null>(null);
  let vice = $state(false);
  let day = $state<number | null>(null);
  let leaving = $state(false);
  let stop = $state("0");
  let region = $state("0");
  const days = $derived(Array.from({ length: 7 }, (_, at) => (game.day ?? 0) + at));
  const home = $derived(race.career?.regions.map((one) => one.place) ?? []);
  const first = $derived(game.info?.countries[race.career?.country ?? 0]?.regions[0] ?? 0);
  const options = $derived(home.map((place) => ({ value: String(place.id - first), label: game.name(place) })));
  /** Only the first channels move when one does, so that the week always has all of its money. */
  function split(at: number, value: number) {
    const now = [...(shares ?? data?.split ?? [])];
    const others = now.reduce((sum, share, index) => (index === at ? sum : sum + share), 0);
    let left = 100 - value;
    const next = now.map((share, index) => {
      if (index === at) return value;
      const part = others ? Math.floor((share * (100 - value)) / others) : Math.floor((100 - value) / 3);
      left -= part;
      return part;
    });
    const last = at === 3 ? 2 : 3;
    next[last]! += left;
    shares = next;
  }
  const stopTone = (kind: number): Tone =>
    (["you", "party-1", "party-2", "you", "you", "positive", "party-1", "party-2", "warning", "party-3"] as const)[
      kind
    ] ?? "party-3";
</script>

{#if !race.known}
  <div class="alone"><Loading lines={8} /></div>
{:else if !data || !rules}
  <div class="alone">
    <EmptyState main title={m.none} text={m.noneText} icon="elections">
      <Button variant="primary" href="#/career">{i18n.m.votes.race.nav.career}</Button>
    </EmptyState>
  </div>
{:else}
  {const me = $derived(race.career!)}
  {const free = $derived(data.limit - data.spent)}
  <Panel edge="right" width={400} label={m.ticket}>
    <CardTitle title={m.ticket} />
    <div class="card" style:background={shade(colors[data.color] ?? "you")}>
      <Portrait person={portrait(me.person)} name={me.person.name} shape="photo" size={150} height={190} />
      <div>
        <strong class="t-title">{me.person.name.split(" ")[0]}</strong>
        <p class="t-lead">{data.slogan || officeOf(data.seat, false)}</p>
        <p class="t-detail">{data.vice ? fill(m.vice, { name: data.vice.person.name }) : m.noVice}</p>
      </div>
    </div>
    <Swatches
      label={m.color}
      option={i18n.m.character.option}
      colors={colors.map((color) => shade(color))}
      value={data.color}
      onchange={(color) => race.step({ do: "style", tone: data.tone, color })}
    />
    <div class="line">
      <TextField
        label={m.slogan}
        value={slogan ?? data.slogan}
        maxlength={60}
        oninput={(text: string) => (slogan = text)}
      />
      {#if slogan !== null && slogan.trim() !== data.slogan && slogan.trim()}
        <Button
          size="small"
          onclick={async () => {
            if (await race.step({ do: "slogan", text: slogan ?? "" })) slogan = null;
          }}
        >
          {m.saveSlogan}
        </Button>
      {/if}
    </div>
    <Chips
      label={m.tone}
      options={rules.tones.map((one, at) => ({ value: String(at), label: told(one) }))}
      value={String(data.tone)}
      onchange={(value) => race.step({ do: "style", tone: Number(value), color: data.color })}
    />
    <Button onclick={() => (vice = true)}>{m.chooseVice}</Button>
    <CardTitle title={m.team} />
    <Rows items={rules.roles.map((one, at) => ({ one, at, who: data.team[at] }))} padding={8}>
      {#snippet row({ one, at, who })}
        <div class="post">
          {#if who}
            <PersonRow
              person={portrait(who.person)}
              name={who.person.name}
              role={told(one)}
              state={String(who.skill)}
              tone={markTone(who.skill)}
              size={44}
            />
          {:else}<ItemRow title={told(one)} text={m.empty} />{/if}
          <Button
            size="small"
            busy={race.busy}
            onclick={async () => {
              if (await race.step({ do: "names", role: at })) role = at;
            }}
          >
            {who ? m.change : m.hire}
          </Button>
        </div>
      {/snippet}
    </Rows>
    <Button variant="danger" onclick={() => (leaving = true)}>{m.leave}</Button>
  </Panel>
  <Board>
    <ScreenTitle
      title={power.office?.office &&
      officeOf(data.seat, true) &&
      power.office.governs &&
      power.office.place.id === data.place.id
        ? m.again
        : `${m.title}: ${officeOf(data.seat, false)}`}
      sub={data.runoff
        ? `${m.runoff}, ${f.plural(m.days, data.day - (game.day ?? 0))}`
        : f.plural(m.days, data.day - (game.day ?? 0))}
    >
      <Figures>
        <Figure label={m.intent} value={f.percent(data.share)} />
        <Figure label={m.against} value={f.percent(data.against)} />
        <Figure label={m.cash} value={f.compact(data.cash)} change={fill(m.of, { value: f.compact(data.limit) })} />
        <Figure label={m.tired} value={f.number(data.tired)} valueTone={data.tired > 70 ? "critical" : undefined} />
      </Figures>
    </ScreenTitle>
    {#each data.debates.filter((one) => !one.done && one.day === game.day) as one (one.day)}
      <Card>
        <ItemRow title={m.debateToday} text={i18n.m.votes.debate.noneText} tone="you">
          <Button variant="primary" href="#/debate">{m.enter}</Button>
        </ItemRow>
      </Card>
    {/each}
    <div class="top">
      <Card>
        <CardTitle title={m.agenda}>
          <Switch label={m.auto} checked={data.auto} onchange={(on) => race.step({ do: "auto", on })} />
        </CardTitle>
        <div class="week">
          {#each days as one (one)}
            <div class="day">
              <strong class="t-row">{f.weekday(asDate(one)).slice(0, 3)} {asDate(one).getUTCDate()}</strong>
              {#each data.agenda.filter((stop) => stop.day === one) as item (item.kind + game.name(item.place))}
                <button
                  type="button"
                  class="t-caption"
                  style:background={shade(stopTone(item.kind))}
                  title={fill(m.remove, { what: told(rules.stops[item.kind]) })}
                  onclick={() => race.step({ do: "unplan", day: one, kind: item.kind })}
                >
                  {told(rules.stops[item.kind])}, {game.name(item.place)}
                </button>
              {/each}
              {#each data.debates.filter((debate) => debate.day === one) as debate (debate.day)}
                <span class="t-caption debate">{i18n.m.votes.debate.title}</span>
              {/each}
              <button type="button" class="t-caption add" onclick={() => (day = one)}>{m.add}</button>
            </div>
          {/each}
        </div>
      </Card>
      <Card>
        <CardTitle title={m.spend} note={m.spendNote} />
        {#each rules.channels as channel, at (channel.id)}
          <Slider
            label={told(channel)}
            value={(shares ?? data.split)[at]!}
            text={f.percent((shares ?? data.split)[at]!)}
            step={5}
            oninput={(value) => split(at, value)}
          />
        {/each}
        <Button
          variant="soft"
          disabled={!shares}
          busy={race.busy}
          onclick={async () => {
            if (shares && (await race.step({ do: "split", shares: [...shares] }, m.applied))) shares = null;
          }}
        >
          {m.apply}
        </Button>
      </Card>
    </div>
    <div class="three">
      <Card>
        <CardTitle title={m.places} />
        <table>
          <thead class="t-caption muted">
            <tr>
              <th scope="col">{m.place}</th><th scope="col" class="right">{i18n.m.votes.race.you}</th>
              <th scope="col" class="right">{i18n.m.votes.count.ahead}</th><th scope="col" class="right">{m.effort}</th>
            </tr>
          </thead>
          <tbody>
            {#each data.regions.slice(0, 9) as row (row.place.id)}
              <tr class="t-row">
                <th scope="row">{game.name(row.place)}</th>
                <td class="right numbers">{f.percent(row.you)}</td>
                <td class="right numbers">{row.rival === null ? "" : f.percent(row.rival)}</td>
                <td class="right">
                  <button
                    type="button"
                    class="t-row"
                    style:color={shade((["muted", "body", "warning", "you"] as const)[row.effort])}
                    onclick={() => race.step({ do: "effort", region: row.region, level: (row.effort + 1) % 4 })}
                  >
                    {m.efforts[row.effort]}
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </Card>
      <Card>
        <CardTitle title={m.plan} note={f.plural(m.promises, data.promises.length)} />
        <Rows
          items={rules.promises
            .map((one, at) => ({ one, at, on: data.promises.includes(at) }))
            .sort((a, b) => Number(b.on) - Number(a.on))}
          padding={6}
        >
          {#snippet row({ one, at, on })}
            <ItemRow title={told(one)} text={pleases(one.moods)}>
              <Button
                size="small"
                variant={on ? "soft" : "secondary"}
                onclick={() => race.step({ do: "promise", at, on: !on })}
              >
                {on ? m.unpromise : m.promise}
              </Button>
            </ItemRow>
          {/snippet}
        </Rows>
        <p class="t-caption muted">{m.limit}</p>
      </Card>
      <Card>
        <CardTitle title={m.money}>
          <Tag text={data.hidden ? m.risky : m.legal} tone={data.hidden ? "critical" : "positive"} />
        </CardTitle>
        <div class="ring">
          <Ring
            label={m.money}
            title={f.compact(data.raised.reduce((a, b) => a + b, 0))}
            sub={m.cash}
            parts={data.raised.map((value, at) => ({
              value: Math.max(0, value),
              tone: (["positive", "you", "party-1", "critical"] as const)[at]!,
            }))}
          />
          <Legend
            items={data.raised.map((value, at) => ({
              label: m.sources[at]!,
              tone: (["positive", "you", "party-1", "critical"] as const)[at]!,
              note: f.compact(value),
            }))}
          />
        </div>
        <Meter
          label={fill(m.cap, { value: f.compact(data.limit) })}
          value={(data.spent * 100) / Math.max(1, data.limit)}
          text={f.compact(data.spent)}
          tone={free > 0 ? "you" : "critical"}
        />
        {#if data.fined}<KeyValues rows={[{ label: m.fine, value: f.compact(data.fined), tone: "critical" }]} />{/if}
        <Rows items={data.offers} padding={8}>
          {#snippet row(offer)}
            <div class="offer">
              <ItemRow
                title={`${m.offers[offer.kind]}: ${f.compact(offer.amount)}`}
                text={offer.legal ? m.legal : m.offerIllegal}
                tone={offer.legal ? "positive" : "critical"}
              />
              <span>
                <Button size="small" onclick={() => race.step({ do: "donation", offer: offer.number, yes: true })}>
                  {m.accept}
                </Button>
                <Button size="small" onclick={() => race.step({ do: "donation", offer: offer.number, yes: false })}>
                  {m.refuse}
                </Button>
              </span>
            </div>
          {/snippet}
        </Rows>
        {#if data.debates.length}
          <CardTitle title={m.debates} small />
          <Rows items={data.debates} padding={6}>
            {#snippet row(one)}
              <ItemRow
                title={fill(m.debateDay, { date: date(one.day) })}
                tag={one.done ? (one.said.length ? m.debateDone : m.debateMissed) : undefined}
                tone={one.said.length ? "positive" : "warning"}
              />
            {/snippet}
          </Rows>
        {/if}
      </Card>
    </div>
  </Board>
  <Dialog open={role !== null} title={told(rules.roles[role ?? 0])} onclose={() => (role = null)}>
    <Rows items={data.names.filter((one) => one.body === role)} padding={8}>
      {#snippet row(one)}
        <div class="post">
          <PersonRow
            person={portrait(one.person)}
            name={one.person.name}
            role={i18n.m.traits.professions[one.profession]![one.person.female ? 0 : 1]!}
            state={String(one.skill)}
            tone={markTone(one.skill)}
            size={44}
          />
          <Button
            size="small"
            variant="soft"
            busy={race.busy}
            onclick={async () => {
              if (
                await race.step(
                  { do: "hire", role: one.body, person: one.person.id },
                  fill(m.hired, { name: one.person.name }),
                )
              )
                role = null;
            }}
          >
            {fill(m.hireFor, { value: f.compact(data.helps) })}
          </Button>
        </div>
      {/snippet}
    </Rows>
    {#snippet actions()}<Button onclick={() => (role = null)}>{i18n.m.ministries.keep}</Button>{/snippet}
  </Dialog>
  <Dialog open={vice} title={m.chooseVice} onclose={() => (vice = false)}>
    <p class="t-detail muted">{m.viceText}</p>
    <Rows items={data.partners} padding={8}>
      {#snippet row(one)}
        <div class="post">
          <PersonRow
            person={portrait(one.person)}
            name={one.person.name}
            role={partyName(one.kind)}
            state={f.percent(one.liked)}
            size={44}
          />
          <Button
            size="small"
            variant="soft"
            onclick={async () => {
              if (await race.step({ do: "vice", person: one.person.id }, fill(m.viceDone, { name: one.person.name })))
                vice = false;
            }}
          >
            {i18n.m.votes.transition.choose}
          </Button>
        </div>
      {/snippet}
    </Rows>
    {#snippet actions()}<Button onclick={() => (vice = false)}>{i18n.m.ministries.keep}</Button>{/snippet}
  </Dialog>
  <Dialog open={day !== null} title={fill(m.addTo, { day: date(day ?? 0) })} onclose={() => (day = null)}>
    <Select
      label={m.what}
      options={rules.stops.map((one, at) => ({ value: String(at), label: told(one) }))}
      value={stop}
      onchange={(value) => (stop = value)}
    />
    <p class="t-detail muted">{pleases(rules.stops[Number(stop)]?.moods ?? {})}</p>
    <Select label={m.where} {options} value={region} onchange={(value) => (region = value)} />
    {#snippet actions()}
      <Button onclick={() => (day = null)}>{i18n.m.ministries.keep}</Button>
      <Button
        variant="primary"
        onclick={async () => {
          if (day !== null && (await race.step({ do: "plan", day, kind: Number(stop), region: Number(region) })))
            day = null;
        }}
      >
        {m.add}
      </Button>
    {/snippet}
  </Dialog>
  <Dialog open={leaving} title={m.leave} onclose={() => (leaving = false)}>
    <p class="t-base body">{m.leaveText}</p>
    {#snippet actions()}
      <Button onclick={() => (leaving = false)}>{m.stay}</Button>
      <Button
        variant="danger"
        onclick={async () => {
          if (await race.step({ do: "withdraw" }, m.left)) leaving = false;
        }}
      >
        {m.leave}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .card {
    border-radius: var(--radius-card);
    padding: var(--space-14);
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-14);
    color: var(--bg);
  }

  .line,
  .post {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-10);
  }

  .line {
    align-items: end;
  }

  .top {
    display: grid;
    grid-template-columns: minmax(0, 2fr) minmax(280px, 1fr);
    gap: var(--gap-cards);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(310px, 1fr));
    gap: var(--gap-cards);
  }

  .week {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: var(--space-8);
  }

  .day {
    border: 1px solid var(--line);
    border-radius: var(--radius-tile);
    padding: var(--space-8);
    min-height: 150px;
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    overflow-wrap: anywhere;
  }

  .day button,
  .debate {
    border: 0;
    border-radius: var(--radius-tile);
    padding: var(--space-6);
    color: var(--bg);
    font-weight: 600;
    text-align: left;
  }

  .debate {
    background: var(--warning);
  }

  .day .add {
    margin-top: auto;
    background: none;
    border: 1px dashed var(--line-strong);
    color: var(--muted);
    text-align: center;
  }

  .day .add:hover {
    color: var(--ink);
  }

  .ring {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-14);
  }

  .offer {
    display: grid;
    gap: var(--space-8);
  }

  .offer span {
    display: flex;
    gap: var(--space-8);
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
    padding: var(--space-8) 0;
  }

  tbody th {
    font-weight: 600;
  }

  tbody button {
    background: none;
    border: 0;
    padding: 0;
    font-weight: 600;
  }

  tbody button:hover {
    text-decoration: underline;
  }

  .right {
    text-align: right;
  }

  @media (max-width: 1500px) {
    .top {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
