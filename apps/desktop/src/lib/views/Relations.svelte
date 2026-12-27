<script lang="ts">
  import type { Move, RelationsDetails, RequestInfo, TieDetails, VisitInfo } from "../engine/affairs.ts";
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Icon from "../ui/Icon.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Legend from "../ui/Legend.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import PortraitCard from "../ui/PortraitCard.svelte";
  import Rows from "../ui/Rows.svelte";

  import Select from "../ui/Select.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import { blocName, goalOf, levelTone, said, standingTones, treatyOf } from "../world/affairs.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import EventList from "../world/EventList.svelte";
  import { portrait } from "../world/text.ts";

  /** How a country stands with all the others, and what who governs it can do about each one (GEO-02, GEO-04, GEO-06, GEO-08). */
  const m = $derived(i18n.m.affairs.relations);
  const f = $derived(format());
  type Doing = "visit" | "name" | "aid" | "punish" | "expel" | "cut";
  let other = $state<number | null>(null);
  let doing = $state<Doing | null>(null);
  let country = $state("");
  let topic = $state("0");
  let size = $state("1");
  let how = $state("gift");
  let tie = $state.raw<TieDetails | null>(null);
  const followTie = follow<TieDetails>((found) => (tie = found));
  $effect(() => {
    void [game.month, power.changed];
    if (other === null || other === game.subject) return;
    const asked = { country: game.subject, other };
    followTie(JSON.stringify(asked), () => ask("tie", asked));
  });
  const shown = $derived(tie && tie.other.id === other && tie.place.id === game.subject ? tie : null);
  const when = (day: number) => {
    const [first, second] = f.date(asDate(day)).split(" ");
    return `${first} ${second!.slice(0, 3)}`;
  };
  const visitTitle = (one: VisitInfo) =>
    fill(m.kinds[one.kind]!, { place: game.name(one.with), bloc: blocName(one.bloc) });
  const visitTone: Tone[] = ["warning", "positive", "you", "muted", "critical"];
  const grip = (value: number): [string, Tone] => [
    m.grips[value < 35 ? 0 : value < 55 ? 1 : value < 75 ? 2 : 3]!,
    levelTone(value + 5),
  ];
  const asks = (one: RequestInfo) =>
    fill(m.asks[one.kind]!, { place: game.name(one.from), region: one.region?.name ?? "" });
  function begin(what: Doing, data: RelationsDetails) {
    country = String(other ?? data.countries[0]?.place.id ?? 0);
    doing = what;
  }
  /** What was decided in the dialog, and what to say when it is done. */
  function decided(what: Doing, to: number): [Move, string] {
    const much = Number(size);
    switch (what) {
      case "visit":
        return [{ world: "visit", country: to, topic: Number(topic), host: how === "host" }, m.booked];
      case "name":
        return [{ world: "ambassador", country: to, favour: how === "favour" }, m.named];
      case "aid":
        if (how === "gift") return [{ world: "aid", country: to, size: much }, m.aidDone];
        if (how === "ask") return [{ world: "ask", country: to, size: much }, m.askDone];
        return [{ world: "lend", country: to, size: much, conditions: how === "conditional" }, m.lendDone];
      case "punish":
        return [{ world: "sanction", country: to, embargo: how === "embargo" }, m.done];
      case "expel":
        return [{ world: "expel", country: to }, m.done];
      case "cut":
        return [{ world: "break", country: to }, m.done];
    }
  }
  async function finish() {
    if (doing && (await world.deal(...decided(doing, Number(country))))) doing = null;
  }
  const titles = $derived<Record<Doing, string>>({
    visit: m.book,
    name: m.name,
    aid: m.offer,
    punish: m.punish,
    expel: m.expel,
    cut: m.cut,
  });
  /** What each kind of decision can be, the first one chosen. */
  const ways = $derived<Record<Doing, { value: string; label: string }[]>>({
    visit: [
      { value: "go", label: m.go },
      { value: "host", label: m.host },
    ],
    name: [
      { value: "career", label: m.career },
      { value: "favour", label: m.favour },
    ],
    aid: [
      { value: "gift", label: m.gift },
      { value: "loan", label: m.loan },
      { value: "conditional", label: m.conditional },
      { value: "ask", label: m.ask },
    ],
    punish: [
      { value: "sanction", label: m.sanction },
      { value: "embargo", label: m.embargo },
    ],
    expel: [],
    cut: [],
  });
  $effect(() => {
    if (doing) how = ways[doing][0]?.value ?? "";
  });
</script>

<CountryView question="relations">
  {#snippet children(data)}
    {const mine = $derived(data.desk !== null && world.governs(data.place.id))}
    <div class="screen">
      <div class="main">
        <div class="stage">
          <WorldMap
            label={fill(m.title, { place: game.name(data.place) })}
            tones={new Map(data.countries.map((one) => [one.place.id, standingTones[one.standing]!]))}
            mine={data.place.id}
            selected={other === null ? null : { kind: "country", id: other }}
            onpick={(place) => {
              const id =
                place.kind === "country" ? place.id : place.kind === "region" ? game.countryOf(place.id) : null;
              if (id !== null) other = id === data.place.id ? null : id;
            }}
          />
          <div class="title">
            <Panel kind="float">
              <h1 class="t-title">{fill(m.title, { place: game.name(data.place) })}</h1>
              <span class="t-caption muted">
                {fill(m.sub, { countries: data.countries.length, embassies: data.embassies })}
              </span>
              <CountryPicker />
            </Panel>
          </div>
          <div class="legend">
            <Panel kind="float">
              <Legend
                items={[5, 4, 3, 2, 1, 0]
                  .filter((at) => at > 1 || data.countries.some((one) => one.standing === at))
                  .map((at) => ({ label: i18n.m.affairs.standing[at]!, tone: standingTones[at]! }))}
              />
            </Panel>
          </div>
        </div>
        <div class="leaders">
          {#each data.leaders.slice(0, 5) as one (one.place.id)}
            {#if one.person}
              <PortraitCard
                person={portrait(one.person)}
                name={one.person.name}
                role={game.name(one.place)}
                height={96}
              >
                <Meter
                  label={mine ? m.withYou : m.trust}
                  value={one.trust}
                  text={f.number(one.trust)}
                  tone={levelTone(one.trust)}
                />
                <span class="t-detail body">{one.broken ? m.broken : m.wishes[one.wish as keyof typeof m.wishes]}</span>
                <div class="push">
                  {#if mine}
                    <Button
                      full
                      size="small"
                      disabled={one.called || one.broken}
                      title={one.called ? m.called : undefined}
                      busy={world.busy}
                      onclick={() => world.deal({ world: "call", country: one.place.id }, m.calledNow)}
                    >
                      {m.call}
                    </Button>
                  {:else}
                    <Button full size="small" onclick={() => (other = one.place.id)}>{i18n.m.power.open}</Button>
                  {/if}
                </div>
              </PortraitCard>
            {/if}
          {/each}
        </div>
      </div>
      <Panel width={400} label={m.detail}>
        {#if shown}
          {@render pair(shown, data, mine)}
        {:else}
          {@render desk(data, mine)}
        {/if}
      </Panel>
    </div>
    <Dialog open={doing !== null} title={doing ? titles[doing] : ""} onclose={() => (doing = null)}>
      <Select
        label={m.country}
        options={data.countries
          .map((one) => ({ value: String(one.place.id), label: game.name(one.place) }))
          .sort((a, b) => a.label.localeCompare(b.label, i18n.language))}
        value={country}
        onchange={(value) => (country = value)}
      />
      {#if doing && ways[doing].length}
        <Chips label={m.kind} options={ways[doing]} value={how} onchange={(value) => (how = value)} />
      {/if}
      {#if doing === "visit"}
        <Select
          label={m.topic}
          options={(world.rules?.goals ?? []).map((one, at) => ({ value: String(at), label: said(one) }))}
          value={topic}
          onchange={(value) => (topic = value)}
        />
      {:else if doing === "aid"}
        <p class="t-caption muted">{m.size}</p>
        <Chips
          label={m.size}
          options={m.sizes.map((label, at) => ({
            value: String(at + 1),
            label:
              how === "ask" ? label : `${label}: ${f.money((data.help[at] ?? 0) * (how === "gift" ? 1 : 3), "USD")}`,
          }))}
          value={size}
          onchange={(value) => (size = value)}
        />
      {:else if doing === "punish"}<p class="t-base body">{m.sanctionText}</p>
      {:else if doing === "expel"}<p class="t-base body">{m.expelText}</p>
      {:else if doing === "cut"}<p class="t-base body">{m.cutText}</p>{/if}
      {#snippet actions()}
        <Button onclick={() => (doing = null)}>{m.keep}</Button>
        <Button
          variant={doing === "cut" || doing === "expel" || doing === "punish" ? "danger" : "primary"}
          busy={world.busy}
          onclick={() => finish()}
        >
          {m.sure}
        </Button>
      {/snippet}
    </Dialog>
  {/snippet}
</CountryView>

{#snippet desk(data: RelationsDetails, mine: boolean)}
  {#if data.desk && mine}
    {const agenda = $derived(data.desk.visits.filter((one) => one.state < 3).sort((a, b) => a.day - b.day))}
    <CardTitle title={m.agenda}>
      <Button variant="primary" onclick={() => begin("visit", data)}>{m.book}</Button>
    </CardTitle>
    {#if agenda.length}
      <Rows items={agenda.slice(0, 4)} label={m.agenda} tall>
        {#snippet row(one)}
          <div class="visit">
            <strong class="t-row">{when(one.day)}</strong>
            <span class="words">
              <span class="t-row">{visitTitle(one)}</span>
              <span class="t-detail body">{goalOf(one.topic)}</span>
            </span>
            {#if one.state === 1}
              <Button
                size="small"
                busy={world.busy}
                onclick={() => world.deal({ world: "prepare", visit: one.number }, m.prepared)}
              >
                {m.prepare}
              </Button>
            {:else}<Tag text={m.states[one.state]!} tone={visitTone[one.state]} />{/if}
          </div>
        {/snippet}
      </Rows>
    {:else}<p class="t-detail muted">{m.noAgenda}</p>{/if}
    <CardTitle title={m.ambassadors}>
      <Button size="small" onclick={() => begin("name", data)}>{m.name}</Button>
    </CardTitle>
    <Rows items={data.desk.ambassadors.slice(0, 3)} label={m.ambassadors} tall>
      {#snippet row(one)}
        {const [state, tone] = $derived(grip(one.grip))}
        <PersonRow
          person={portrait(one.person)}
          name={one.person.name}
          role={fill(m.inPlace, { place: game.name(one.place) })}
          note={one.favour ? m.favour : m.career}
          {state}
          {tone}
        />
      {/snippet}
    </Rows>
    <CardTitle title={m.help} />
    {#if data.desk.requests.length}
      <Rows items={data.desk.requests} label={m.help} tall>
        {#snippet row(one)}
          <ItemRow
            title={asks(one)}
            text={`${one.money === null ? "" : `${f.money(one.money, "USD")}, `}${fill(m.until, { date: when(one.due) })}`}
          >
            <Button
              size="small"
              busy={world.busy}
              onclick={() => world.deal({ world: "reply", request: one.number, yes: false }, m.refused)}
            >
              {m.refuse}
            </Button>
            <Button
              size="small"
              variant="soft"
              busy={world.busy}
              onclick={() => world.deal({ world: "reply", request: one.number, yes: true }, m.accepted)}
            >
              {m.accept}
            </Button>
          </ItemRow>
        {/snippet}
      </Rows>
    {/if}
    {@render loans(data)}
  {:else}
    <CardTitle title={fill(m.legend, { place: game.name(data.place) })} />
    <KeyValues
      rows={[
        { label: m.regime, value: i18n.m.affairs.regimes[data.regime]! },
        { label: m.goals, value: data.goals.map((goal) => goalOf(goal)).join(", ") },
      ]}
    />
    <CardTitle title={m.treaties} note={f.number(data.treaties.filter((one) => one.ended === null).length)} small />
    {@render treaties(data.treaties.filter((one) => one.ended === null).slice(0, 7), false)}
    {@render loans(data)}
    <p class="t-detail muted">{m.onlyHead}</p>
  {/if}
  {#if mine}
    <div class="acts">
      <Button full onclick={() => begin("aid", data)}>{m.offer}</Button>
      <Button full onclick={() => begin("punish", data)}>{m.punish}</Button>
      <Button full onclick={() => begin("expel", data)}>{m.expel}</Button>
      <Button full variant="danger" onclick={() => begin("cut", data)}>{m.cut}</Button>
    </div>
  {/if}
{/snippet}

{#snippet loans(data: RelationsDetails)}
  {#if data.loans.length}
    <KeyValues
      rows={data.loans.map((one) => ({
        label: fill(one.gave ? m.gave : m.owes, { place: game.name(one.with) }),
        value: fill(one.late ? m.late : m.onTime, { value: f.money(one.left, "USD") }),
        tone: one.late ? "critical" : "positive",
      }))}
    />
  {:else if !data.desk?.requests.length}<p class="t-detail muted">{m.noHelp}</p>{/if}
{/snippet}

{#snippet treaties(list: RelationsDetails["treaties"], mine: boolean)}
  {#if list.length}
    <Rows items={list} label={m.treaties} tall>
      {#snippet row(one)}
        <ItemRow
          title={said(treatyOf(one.kind))}
          text={`${game.name(one.with)}, ${fill(m.until, { date: f.monthShort(asDate(one.until)) })}`}
        >
          {#if mine}<Button
              size="small"
              variant="quiet"
              busy={world.busy}
              onclick={() => world.deal({ world: "denounce", treaty: one.number }, m.done)}
            >
              {m.denounce}
            </Button>{/if}
        </ItemRow>
      {/snippet}
    </Rows>
  {:else}<p class="t-detail muted">{m.noTreaties}</p>{/if}
{/snippet}

{#snippet pair(one: TieDetails, data: RelationsDetails, mine: boolean)}
  <CardTitle title={game.name(one.other)}>
    <Button size="small" variant="quiet" onclick={() => (other = null)}>{m.keep}</Button>
  </CardTitle>
  <div>
    <Tag
      text={i18n.m.affairs.standing[one.standing]!}
      tone={standingTones[one.standing] === "off" ? "muted" : standingTones[one.standing]}
    />
  </div>
  {#if one.head}
    <PersonRow
      person={portrait(one.head)}
      name={one.head.name}
      role={i18n.m.affairs.regimes[one.regime]!}
      note={m.wishes[one.wish as keyof typeof m.wishes]}
    />
  {/if}
  <Meter label={m.trust} value={one.trust} text={f.number(one.trust)} tone={levelTone(one.trust)} />
  <Meter
    label={m.tension}
    value={one.tension}
    text={f.number(one.tension)}
    tone={one.tension > 50 ? "critical" : one.tension > 25 ? "warning" : "muted"}
  />
  <div>
    <KeyValues
      height={32}
      rows={[
        { label: m.dependence, value: f.percent(one.trade, 1) },
        { label: m.goals, value: goalOf(one.goals[0]) },
      ]}
    />
  </div>
  {#if one.dispute}
    <ItemRow
      icon="alert"
      tone="warning"
      title={m.dispute}
      text={said(world.rules?.disputes.find((line) => line.number === one.dispute?.kind))}
    >
      <Button size="small" href="#/conflicts/{one.dispute.number}">{i18n.m.power.open}</Button>
    </ItemRow>
  {/if}
  <CardTitle title={m.treaties} small />
  {@render treaties(one.treaties, mine)}
  {#if one.events.length}
    <CardTitle title={m.past} small />
    <EventList events={one.events.slice(0, 5)} />
  {/if}
  {#if mine}
    <div class="acts">
      <Button full variant="soft" href="#/negotiation">
        <Icon name="diplomacy" size={18} />{m.negotiate}
      </Button>
      <Button full onclick={() => begin("visit", data)}>{m.book}</Button>
      <Button full onclick={() => begin("aid", data)}>{m.offer}</Button>
      {#if one.flags.sanction || one.flags.embargo}
        <Button full busy={world.busy} onclick={() => world.deal({ world: "lift", country: one.other.id }, m.done)}>
          {m.lift}
        </Button>
      {:else}<Button full onclick={() => begin("punish", data)}>{m.punish}</Button>{/if}
      <Button full onclick={() => begin("expel", data)} disabled={one.flags.expelled || one.flags.broken}>
        {m.expel}
      </Button>
      {#if one.flags.broken}
        <Button full busy={world.busy} onclick={() => world.deal({ world: "restore", country: one.other.id }, m.done)}>
          {m.restore}
        </Button>
      {:else}<Button full variant="danger" onclick={() => begin("cut", data)}>{m.cut}</Button>{/if}
    </div>
  {/if}
{/snippet}

<style>
  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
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
    min-height: 0;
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
    pointer-events: none;
  }

  .leaders {
    flex: none;
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: var(--gap-cards);
    padding: var(--space-16) var(--space-20);
    border-top: 1px solid var(--line);
  }

  .push {
    margin-top: auto;
    padding-top: var(--space-6);
  }

  .visit {
    display: flex;
    align-items: center;
    gap: var(--space-14);
  }

  .visit > strong {
    flex: none;
    width: 52px;
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .acts {
    margin-top: auto;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  /* Two in each line, and one when the text is large. */
  .acts > :global(*) {
    flex: 1 1 45%;
    width: auto;
    min-width: max-content;
  }

  @media (max-width: 1500px) {
    .leaders {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }

    .leaders > :global(:nth-child(5)) {
      display: none;
    }
  }
</style>
