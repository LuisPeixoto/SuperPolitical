<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { GovernmentDetails, MinistryInfo } from "../engine/government.ts";
  import type { AgencyInfo } from "../engine/institutions.ts";
  import type { SocietyDetails } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import { bodyName, partyName, power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Figure from "../ui/Figure.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import Slider from "../ui/Slider.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { agencyName } from "../world/institutions.ts";
  import { markTone } from "../world/power.ts";
  import { ago, people, portrait, profession } from "../world/text.ts";

  /** Each ministry up close: who runs it, how it works and what the head of the government can do with it (GOV-04, GOV-05). */
  let { body }: { body: number | null } = $props();
  const m = $derived(i18n.m.ministries);
  const f = $derived(format());
  let society = $state.raw<SocietyDetails | null>(null);
  const followSociety = follow<SocietyDetails>((found) => (society = found));
  $effect(() => {
    void game.month;
    const country = game.subject;
    followSociety(String(country), () => ask("society", { country }));
  });
  /** The bodies linked to the ministries, which only the country of the player has one by one. */
  let agencies = $state.raw<AgencyInfo[]>([]);
  const followAgencies = follow<AgencyInfo[]>((found) => (agencies = found));
  $effect(() => {
    void [game.month, power.changed];
    const country = game.subject;
    followAgencies(String(country), async () => (await ask("agencies", { country })).agencies);
  });
  const w = $derived(i18n.m.institutions.agencies);
  const ruleOf = (one: AgencyInfo) => institutions.rules?.agencies.find((rule) => rule.number === one.number);
  /** Who governs may choose when the chair is empty, or when there is no term to respect. */
  const free = (one: AgencyInfo) =>
    !one.director || !institutions.rules?.agencyKinds.find((kind) => kind.id === ruleOf(one)?.kind)?.term;
  const autonomy = (value: number): 0 | 1 | 2 => (value > 62 ? 2 : value > 36 ? 1 : 0);
  let naming = $state<number | null>(null);
  async function put(agency: number, close: boolean) {
    if (await institutions.do({ watch: "director", agency, close }, w.named)) naming = null;
  }
  /** What the player is choosing: a new minister, a ministry to create, to join or to close. */
  let asking = $state<"search" | "create" | "merge" | "close" | null>(null);
  const rule = (number: number) => power.rules?.bodies.find((one) => one.number === number);
  const services = ["health", "education", "transport", "water", "energy", "internet", "safety", "housing"];
  /** A goal as a mark from 0 to 100 and how it is written. */
  function goal(data: GovernmentDetails, id: string): { value: number; text: string } | null {
    const service = services.indexOf(id.replace("Service", "").replace("school", "education"));
    if (id.endsWith("Service") && service >= 0) {
      const mark = data.services[service]! / 10;
      return { value: mark, text: f.number(mark) };
    }
    if (id === "base")
      return { value: (data.inside[0] * 100) / Math.max(1, data.members[0]), text: f.number(data.inside[0]) };
    if (id === "trust") return { value: data.trust, text: f.percent(data.trust) };
    const told = society?.indicators[id as keyof SocietyDetails["indicators"]];
    if (!told) return null;
    const inverse = ["babies", "poverty", "hunger", "idle"].includes(id);
    return {
      value: inverse ? Math.max(4, 100 - told.value * (id === "babies" ? 1 : 2)) : told.value,
      text:
        id === "babies" ? fill(i18n.m.units.perThousand, { value: f.number(told.value, 1) }) : f.percent(told.value, 1),
    };
  }
  const party = (data: GovernmentDetails, post: MinistryInfo) =>
    post.party === null ? i18n.m.cabinet.noParty : partyName(data.parties[post.party]?.kind ?? null);
  async function search(number: number) {
    if (await power.act({ do: "search", body: number })) asking = "search";
  }
</script>

<CountryView question="government">
  {#snippet children(data)}
    {const post = $derived(data.ministries.find((one) => one.body === body) ?? data.ministries[0]!)}
    {const about = $derived(rule(post.body))}
    {const restless = $derived(data.ministries.filter((one) => one.body !== post.body && one.loyalty < 45).slice(0, 3))}
    {const votes = $derived(post.party === null ? 0 : (data.parties[post.party]?.seats[0] ?? 0))}
    <div class="screen">
      <Panel edge="right" width={370} label={f.plural(m.title, data.ministries.length)}>
        <CardTitle title={f.plural(m.title, data.ministries.length)} />
        <div class="list">
          {#each data.ministries as one (one.body)}
            <a href="#/ministries/{one.body}" aria-current={one.body === post.body ? "true" : undefined}>
              <Portrait person={portrait(one.minister)} name={one.minister.name} size={40} silent />
              <span class="words">
                <strong class="t-row">{bodyName(one.body)}</strong>
                <span class="t-caption muted">{one.minister.name}</span>
              </span>
              <b class="t-row numbers" style:color={tone(markTone(one.record))}>{one.record}</b>
            </a>
          {/each}
        </div>
        <p class="t-caption muted">{m.note}</p>
        {#if data.mine}
          <div class="three">
            <Button full onclick={() => (asking = "create")}>{m.create}</Button>
            <Button full onclick={() => (asking = "merge")}>{m.merge}</Button>
            <Button full onclick={() => (asking = "close")}>{m.close}</Button>
          </div>
        {/if}
      </Panel>
      <Board>
        <header>
          <Portrait person={portrait(post.minister)} name={post.minister.name} shape="photo" size={150} height={170} />
          <div class="about">
            <h1 class="t-title">{fill(m.ministry, { name: bodyName(post.body) })}</h1>
            <p class="t-base body">
              <a href="#/person/{post.minister.id}">{post.minister.name}</a>, {profession(post.minister, {
                profession: post.profession,
              } as never).toLocaleLowerCase()}, {party(data, post)}
            </p>
            <div class="tags">
              <Tag text={`${m.skill} ${post.skill}`} tone={markTone(post.skill)} />
              <Tag text={`${m.loyalty} ${post.loyalty}`} tone={markTone(post.loyalty)} />
              <Tag text={votes ? fill(m.votes, { count: votes }) : m.noVotes} tone={votes ? "positive" : "warning"} />
            </div>
            <p class="t-caption muted">{fill(m.since, { when: ago(post.since) })}</p>
          </div>
          <div class="actions">
            {#if data.mine}
              <Button
                variant="primary"
                busy={power.busy}
                onclick={() => power.act({ do: "mediate", body: post.body }, m.mediated)}
              >
                {m.mediate}
              </Button>
              <Button busy={power.busy} onclick={() => search(post.body)}>{m.replace}</Button>
            {:else}<CountryPicker />{/if}
          </div>
        </header>
        <div class="figures">
          <Card><Figure label={m.money} value={f.compact(post.money)} /></Card>
          <Card><Figure label={m.staff} value={people(post.staff)} /></Card>
          <Card><Figure label={m.record} value={f.number(post.record)} valueTone={markTone(post.record)} /></Card>
          <Card><Figure label={i18n.m.month.popularity} value={f.percent(data.approval)} /></Card>
        </div>
        <div class="pair">
          <Card spread>
            <CardTitle title={m.goals} />
            {#each about?.goals ?? [] as id (id)}
              {const told = $derived(goal(data, id))}
              {#if told}<Meter
                  label={m.goalNames[id] ?? id}
                  value={told.value}
                  text={told.text}
                  tone={markTone(told.value)}
                />{/if}
            {/each}
            <Meter label={m.record} value={post.record} text={f.number(post.record)} tone={markTone(post.record)} />
          </Card>
          <Card spread>
            <CardTitle title={m.spending} />
            <Meter label={m.payroll} value={45} text={f.compact(post.money * 0.45)} tone="party-1" />
            <Meter label={m.purchases} value={55} text={f.compact(post.money * 0.55)} />
          </Card>
        </div>
        <Card>
          {const linked = $derived(agencies.filter((one) => ruleOf(one)?.body === post.body))}
          <CardTitle title={w.title} />
          {#if linked.length}
            <Table
              label={w.title}
              rows={linked}
              id={(row) => String(row.number)}
              rowHeight={42}
              onopen={data.mine ? (row) => (naming = free(row) ? row.number : null) : undefined}
              columns={[
                { key: "body", label: w.body, width: 38, text: (row) => agencyName(row.number) },
                {
                  key: "director",
                  label: w.director,
                  width: 34,
                  text: (row) =>
                    !row.director
                      ? w.vacant
                      : row.until
                        ? fill(w.term, { name: row.director.name, year: asDate(row.until).getUTCFullYear() })
                        : row.director.name,
                  tone: (row) => (row.director ? undefined : "critical"),
                },
                {
                  key: "record",
                  label: m.record,
                  width: 14,
                  align: "right",
                  text: (row) => f.number(row.record),
                  tone: (row) => markTone(row.record),
                },
                {
                  key: "free",
                  label: w.free,
                  width: 14,
                  align: "right",
                  text: (row) => w.frees[autonomy(row.free)]!,
                  tone: (row) => (["critical", "warning", "positive"] as const)[autonomy(row.free)],
                },
              ]}
            />
          {:else}<p class="t-base muted">{agencies.length ? w.none : w.elsewhere}</p>{/if}
        </Card>
        <div class="pair">
          <Card>
            <CardTitle title={m.power} />
            {#if data.mine}
              <Slider
                label={m.power}
                value={post.power}
                step={5}
                text={f.number(post.power)}
                oninput={(value) => power.act({ do: "power", body: post.body, power: value })}
              />
            {:else}<Meter label={m.power} value={post.power} text={f.number(post.power)} tone="party-1" />{/if}
            <p class="t-detail muted">{m.powerNote}</p>
          </Card>
          <Card>
            <CardTitle title={m.others} />
            {#if restless.length}<Rows items={restless} padding={8}>
                {#snippet row(one)}
                  <PersonRow
                    person={portrait(one.minister)}
                    name={one.minister.name}
                    role={bodyName(one.body)}
                    state={i18n.m.cabinet.couldBreak}
                    tone={one.loyalty < 35 ? "critical" : "warning"}
                  />
                {/snippet}
              </Rows>{:else}<p class="t-base muted">{m.calm}</p>{/if}
          </Card>
        </div>
      </Board>
    </div>
    <Dialog
      open={naming !== null}
      title={fill(w.choose, { agency: agencyName(naming) })}
      onclose={() => (naming = null)}
    >
      <ItemRow title={w.technical} text={w.technicalText}>
        <Button variant="primary" busy={institutions.busy} onclick={() => put(naming!, false)}>{w.name}</Button>
      </ItemRow>
      <ItemRow title={w.close} text={w.closeText}>
        <Button busy={institutions.busy} onclick={() => put(naming!, true)}>{w.name}</Button>
      </ItemRow>
    </Dialog>
    <Dialog
      open={asking === "search"}
      kind="sheet"
      title={fill(m.searching, { body: bodyName(post.body) })}
      onclose={() => (asking = null)}
    >
      <Rows items={(power.office?.shortlist ?? []).filter((one) => one.body === post.body)} padding={12} tall>
        {#snippet row(one)}
          <div class="candidate">
            <PersonRow
              person={portrait(one.person)}
              name={one.person.name}
              role={profession(one.person, { profession: one.profession } as never)}
              note={one.party === null ? m.technical : partyName(data.parties[one.party]?.kind ?? null)}
              state={String(one.skill)}
              tone={markTone(one.skill)}
            />
            <Meter small label={m.skill} value={one.skill} text={String(one.skill)} tone={markTone(one.skill)} />
            <Meter
              small
              label={m.loyalty}
              value={one.loyalty}
              text={String(one.loyalty)}
              tone={markTone(one.loyalty)}
            />
            <Meter small label={m.honest} value={one.honesty} text={String(one.honesty)} tone={markTone(one.honesty)} />
            <Button
              variant="soft"
              busy={power.busy}
              onclick={async () => {
                const done = fill(m.chosen, { name: one.person.name });
                if (await power.act({ do: "appoint", body: post.body, person: one.person.id }, done)) asking = null;
              }}
            >
              {m.choose}
            </Button>
          </div>
        {/snippet}
      </Rows>
      {#snippet actions()}<Button onclick={() => (asking = null)}>{m.keep}</Button>{/snippet}
    </Dialog>
    <Dialog
      open={asking === "create" || asking === "merge" || asking === "close"}
      title={asking === "merge" ? m.into : m.chooseBody}
      onclose={() => (asking = null)}
    >
      {#if asking === "close"}
        <p class="t-base body">{fill(m.confirmClose, { name: bodyName(post.body) })}</p>
      {:else}
        <Rows
          items={asking === "create"
            ? (power.rules?.bodies ?? []).filter((one) => !data.ministries.some((other) => other.body === one.number))
            : (power.rules?.bodies ?? []).filter(
                (one) => one.number !== post.body && data.ministries.some((other) => other.body === one.number),
              )}
          padding={8}
        >
          {#snippet row(one)}
            <ItemRow title={said(one.name)}>
              <Button
                size="small"
                busy={power.busy}
                onclick={async () => {
                  const act =
                    asking === "create"
                      ? { do: "create" as const, body: one.number }
                      : { do: "merge" as const, body: post.body, into: one.number };
                  if (await power.act(act, m.changed)) asking = null;
                }}
              >
                {asking === "create" ? m.create : m.merge}
              </Button>
            </ItemRow>
          {/snippet}
        </Rows>
      {/if}
      {#snippet actions()}
        <Button onclick={() => (asking = null)}>{m.keep}</Button>
        {#if asking === "close"}
          <Button
            variant="danger"
            busy={power.busy}
            onclick={async () => {
              if (await power.act({ do: "close", body: post.body }, m.changed)) asking = null;
            }}
          >
            {m.close}
          </Button>
        {/if}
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

  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .list a {
    display: flex;
    align-items: center;
    gap: var(--space-12);
    padding: var(--space-6) var(--space-12);
    border: 1px solid var(--line);
    border-radius: var(--radius-tile);
    color: inherit;
    text-decoration: none;
  }

  .list a:hover,
  .list a[aria-current] {
    background: var(--raised);
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .three {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-8);
    margin-top: auto;
  }

  header {
    display: flex;
    gap: var(--space-20);
    flex-wrap: wrap;
  }

  .about {
    flex: 1;
    min-width: 260px;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .about a {
    color: inherit;
  }

  .tags {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .actions {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    min-width: 170px;
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    gap: var(--gap-cards);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(340px, 1fr));
    gap: var(--gap-cards);
  }

  .candidate {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }
</style>
