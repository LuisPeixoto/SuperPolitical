<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { FreeDetails, Foreseen, Tool } from "../engine/lives.ts";
  import type { PlaceId } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { lawName, partyName, power, said } from "../stores/power.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Icon from "../ui/Icon.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Tag from "../ui/Tag.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import type { Tone } from "../ui/types.ts";
  import { blocName, conflictOf, said as saidOf } from "../world/affairs.ts";
  import CountryPicker from "../world/CountryPicker.svelte";
  import Heading from "../world/Heading.svelte";
  import { parameterText } from "../world/power.ts";
  import { date, people } from "../world/text.ts";

  /** A free world: anything can be changed, and the rules go on from there (MOD-03). */
  const m = $derived(i18n.m.lives.free);
  const f = $derived(format());
  // This page has no frame around it, so it asks for the rules by itself.
  void Promise.all([power.load(), world.load()]).catch(() => {});

  type Name = keyof typeof m.names;
  const tools: [Name, string][] = [
    ["country", "world"],
    ["border", "trade"],
    ["person", "character"],
    ["economy", "economy"],
    ["disaster", "alert"],
    ["conflict", "military"],
    ["discovery", "energy"],
    ["regime", "government"],
    ["law", "laws"],
    ["money", "business"],
  ];
  let tool = $state<Name>("country");
  let data = $state.raw<FreeDetails | null>(null);
  let version = $state(0);
  /** The world of a career or of an observer is not changed by hand. */
  const free = $derived(game.pulse.mode === "sandbox");
  let busy = $state(false);
  let seeing = $state(false);
  let seen = $state.raw<Foreseen | null>(null);
  /** What the player moved and did not apply yet, by the name of the control. */
  let moved = $state<Record<string, number>>({});
  let region = $state<number | null>(null);

  const country = $derived(game.subject);
  const get = follow<FreeDetails>((found) => (data = found));
  $effect(() => {
    void [game.day, version];
    const id = country;
    if (free) get(String(id), () => ask("free", { country: id }));
  });
  function clear() {
    [moved, seen] = [{}, null];
  }
  $effect(() => {
    void [country, tool];
    clear();
  });

  const value = (name: string, now: number) => moved[name] ?? now;
  const set = (name: string) => (chosen: number | string) => {
    moved = { ...moved, [name]: Number(chosen) };
    seen = null;
  };
  const laws = $derived((power.rules?.laws ?? []).filter((law) => law.level === "nation"));
  const law = $derived(laws.find((one) => one.number === moved.law) ?? laws[0]);
  const persons = $derived(data ? [...(data.head ? [{ person: data.head, party: -1 }] : []), ...data.leaders] : []);
  const conflicts = $derived(data?.conflicts ?? []);

  /** The changes on the screen, as the engine takes them. */
  const wanted = $derived.by((): Tool[] => {
    if (!data) return [];
    const list: Tool[] = [];
    const has = (name: string) => moved[name] !== undefined;
    if (tool === "country" || tool === "economy") {
      if (has("product")) list.push({ tool: "product", country, percent: moved.product! });
      if (has("inflation")) list.push({ tool: "inflation", country, value: moved.inflation! });
      if (has("idle")) list.push({ tool: "idle", country, value: moved.idle! });
    }
    if (tool === "country") {
      if (has("water")) list.push({ tool: "water", country, dry: moved.water! });
      if (has("approval")) list.push({ tool: "approval", country, value: moved.approval! });
      if (has("forces")) list.push({ tool: "forces", country, people: moved.forces! });
      if (has("bloc") && moved.bloc! >= 0)
        list.push({ tool: "bloc", country, bloc: moved.bloc!, joins: !data.blocs.includes(moved.bloc!) });
      if (has("leader") && moved.leader! > -2)
        list.push({ tool: "leader", country, person: moved.leader! < 0 ? null : moved.leader! });
    }
    if ((tool === "country" || tool === "regime") && has("regime") && moved.regime !== data.regime)
      list.push({ tool: "regime", country, regime: moved.regime! });
    if (tool === "economy")
      data.prices.forEach((_, product) => {
        const percent = moved[`price${product}`];
        if (percent !== undefined) list.push({ tool: "price", product, percent });
      });
    if (tool === "border" && region !== null) list.push({ tool: "border", region, country });
    if (tool === "person" && persons.length)
      list.push({ tool: "person", person: value("person", persons[0]!.person.id), how: value("how", 1) });
    if (tool === "disaster") list.push({ tool: "disaster", country, kind: value("disaster", 0) });
    if (tool === "conflict" && has("peace") && moved.peace! >= 0) list.push({ tool: "peace", conflict: moved.peace! });
    else if (tool === "conflict" && has("against")) list.push({ tool: "war", one: country, other: moved.against! });
    if (tool === "discovery") list.push({ tool: "discovery", country, percent: value("discovery", 50) });
    if (tool === "law" && law)
      list.push({
        tool: "law",
        country,
        law: law.number,
        values: law.parameters.map((parameter, at) => value(`law${law.number}.${at}`, parameter.start)),
      });
    if (tool === "money") list.push({ tool: "money", country, millions: value("money", 1000) });
    return list;
  });

  const refused = (why: string) =>
    toasts.show(i18n.m.power.refusals[why as keyof typeof i18n.m.power.refusals] ?? why, { tone: "warning" });
  async function apply() {
    busy = true;
    try {
      const done = await ask("shape", { country, tools: wanted });
      if (done.refused) return refused(done.refused);
      clear();
      region = null;
      version += 1;
      await world.load();
      toasts.show(m.applied, { tone: "positive" });
    } finally {
      busy = false;
    }
  }
  async function undo() {
    if ((await ask("undo", {})).undone) toasts.show(m.undone);
    version += 1;
    await world.load();
  }
  async function foresee() {
    seeing = true;
    const asked = wanted;
    try {
      const found = await ask("foresee", { country, tools: asked });
      if (found.refused) return refused(found.refused);
      if (asked === wanted) seen = found;
    } finally {
      seeing = false;
    }
  }

  let look = $state<"country" | "region" | "town" | "people">("country");
  const focus = $derived.by((): PlaceId | null => {
    if (look === "country" || look === "people") return null;
    if (look === "region") return { kind: "country", id: country };
    const range = game.info?.countries[country]?.regions;
    return range ? { kind: "region", id: region ?? range[0] } : null;
  });
  function pick(place: PlaceId) {
    if (place.kind === "country") {
      if (tool === "conflict" && moved.against !== undefined) return set("against")(place.id);
      game.country = place.id;
    } else if (place.kind === "region") {
      if (tool === "border") [region, seen] = [place.id, null];
      else game.country = game.countryOf(place.id);
    } else game.country = data?.place.id ?? country;
  }
  function open(name: Name) {
    tool = name;
    if (name === "border") look = "region";
  }

  const countries = $derived(
    (game.info?.countries ?? [])
      .map((one, id) => ({ value: String(id), label: id === country ? m.home : game.name(one) }))
      .sort((a, b) =>
        a.value === String(country)
          ? -1
          : b.value === String(country)
            ? 1
            : a.label.localeCompare(b.label, i18n.language),
      ),
  );
  const regionName = $derived.by(() => (region === null ? m.pick : (game.info?.regions[region]?.[0] ?? "")));
  const result = $derived.by((): { label: string; value: string; tone: Tone }[] => {
    if (!seen) return [];
    const r = m.results;
    const show = (label: string, amount: number, text: string, good: boolean) => ({
      label,
      value: Math.abs(amount) < 0.05 ? m.same : text,
      tone: (Math.abs(amount) < 0.05 ? "muted" : amount > 0 === good ? "positive" : "critical") as Tone,
    });
    const percent = (amount: number) => `${f.signed(amount)}%`;
    const points = (amount: number) => fill(m.points, { value: f.signed(amount) });
    return [
      show(r.product, seen.product, percent(seen.product), true),
      show(r.inflation, seen.inflation, points(seen.inflation), false),
      show(r.poverty, seen.poverty, points(seen.poverty), false),
      show(r.approval, seen.approval, points(seen.approval), true),
      show(r.left, seen.left, `${seen.left > 0 ? "+" : "−"}${people(Math.abs(seen.left))}`, false),
      show(r.food, seen.food, percent(seen.food), false),
    ];
  });
</script>

{#snippet economy(now: FreeDetails)}
  {const share = $derived(value("product", 100))}
  <Slider
    label={m.product}
    value={share}
    min={20}
    max={300}
    text={f.money((now.product * share) / 100, "USD")}
    oninput={set("product")}
  />
  <Slider
    label={m.inflation}
    value={value("inflation", Math.round(now.inflation * 10))}
    min={-50}
    max={1000}
    step={5}
    text={f.percent(value("inflation", Math.round(now.inflation * 10)) / 10, 1)}
    oninput={set("inflation")}
  />
  <Slider
    label={m.idle}
    value={value("idle", Math.round(now.idle * 10))}
    min={5}
    max={600}
    step={5}
    text={f.percent(value("idle", Math.round(now.idle * 10)) / 10, 1)}
    oninput={set("idle")}
  />
{/snippet}
{#snippet regimes(now: FreeDetails)}
  <Select
    label={m.regime}
    options={i18n.m.affairs.regimes
      .map((label, at) => ({ value: String(at), label }))
      .filter((one) => now.votes || one.value !== "0")}
    value={String(value("regime", now.regime))}
    onchange={set("regime")}
  />
{/snippet}

{#if !free}
  <main class="page alone">
    <Heading title={m.title} sub={m.sub} />
    <EmptyState title={m.closed} text={m.closedText} icon="world">
      <Button href="#/world">{m.world}</Button>
    </EmptyState>
  </main>
{:else}
  <main class="page">
    <Heading title={m.title} sub={m.sub}>
      <strong class="t-card-title numbers">{date(game.day ?? 0)}</strong>
      <Tag text={game.pulse.advancing ? m.running : m.editing} tone="you" />
      <Button disabled={!data?.undo} onclick={undo}>{m.undo}</Button>
      <Button href="#/world">{m.world}</Button>
      {#if game.pulse.advancing}
        <Button variant="primary" onclick={() => void game.speed(0)}>{i18n.m.shell.pause}</Button>
      {:else}
        <Button variant="primary" onclick={() => void game.advance("decade")}>{m.run}</Button>
      {/if}
    </Heading>
    <div class="body">
      <nav aria-label={m.tools}>
        <h2 class="t-card-title">{m.tools}</h2>
        <ul>
          {#each tools as [name, icon] (name)}
            <li>
              <button type="button" class="t-control-large" aria-pressed={tool === name} onclick={() => open(name)}>
                <Icon name={icon} size={20} />{m.names[name]}
              </button>
            </li>
          {/each}
        </ul>
        <p class="t-detail muted">
          {#if data?.created}{fill(m.created, { money: f.money(data.created, "USD") })}<br />{/if}
          {#if data?.changes}{f.plural(m.changes, data.changes)}<br />{/if}
          {m.note}
        </p>
      </nav>
      <div class="stage">
        <WorldMap
          label={i18n.m.world.map}
          selected={tool === "border" && region !== null
            ? { kind: "region", id: region }
            : { kind: "country", id: country }}
          mine={country}
          {focus}
          onpick={pick}
        />
        <div class="levels">
          <Panel kind="float">
            <Chips
              label={i18n.m.world.map}
              options={(["country", "region", "town", "people"] as const).map((one) => ({
                value: one,
                text: m.levels[one],
                label: m.levels[one],
              }))}
              value={look}
              onchange={(level) => {
                look = level;
                if (level === "people") tool = "person";
              }}
            />
          </Panel>
        </div>
      </div>
      <Panel width={390} label={m.names[tool]}>
        {#if !data}<Loading lines={8} />{:else}
          <div>
            <h2 class="t-title-side">{game.name(data.place)}</h2>
            <p class="t-base muted">
              {i18n.m.affairs.regimes[data.regime]}, {fill(m.people, { people: people(data.people) })}
            </p>
          </div>
          <CountryPicker />
          {#if tool === "country"}
            {@render economy(data)}
            <Slider
              label={m.water}
              value={value("water", data.drought)}
              max={36}
              text={value("water", data.drought) ? f.plural(m.dry, value("water", data.drought)) : m.noDry}
              oninput={set("water")}
            />
            <Slider
              label={m.approval}
              value={value("approval", Math.round(data.approval * 10))}
              min={20}
              max={950}
              step={5}
              text={f.percent(value("approval", Math.round(data.approval * 10)) / 10)}
              oninput={set("approval")}
            />
            <Slider
              label={m.forces}
              value={value("forces", data.forces)}
              max={Math.max(1000, Math.round(Math.min(data.people / 12, Math.max(data.forces * 4, data.people / 200))))}
              step={Math.max(1, Math.round(data.people / 20000))}
              text={people(value("forces", data.forces))}
              oninput={set("forces")}
            />
            {@render regimes(data)}
            <Select
              label={m.bloc}
              options={[
                { value: "-1", label: i18n.m.newGame.choose },
                ...(world.rules?.organizations ?? []).map((bloc) => ({
                  value: String(bloc.number),
                  label: fill(data!.blocs.includes(bloc.number) ? m.leave : m.enter, { bloc: blocName(bloc.number) }),
                })),
              ]}
              value={String(value("bloc", -1))}
              onchange={set("bloc")}
            />
            <Select
              label={m.leader}
              options={[
                { value: "-2", label: data.head?.name ?? i18n.m.power.noOne },
                ...data.leaders.map(({ person, party }) => ({
                  value: String(person.id),
                  label: `${person.name}, ${partyName(party)}`,
                })),
                { value: "-1", label: m.unknown },
              ]}
              value={String(value("leader", -2))}
              onchange={set("leader")}
            />
          {:else if tool === "economy"}
            {@render economy(data)}
            <CardTitle title={m.price} small />
            {#each data.prices as price, product (product)}
              <Slider
                label={i18n.m.lists.products[product]!}
                value={value(`price${product}`, Math.round(price))}
                min={20}
                max={500}
                text={f.percent(value(`price${product}`, Math.round(price)))}
                oninput={set(`price${product}`)}
              />
            {/each}
          {:else if tool === "border"}
            <KeyValues
              rows={[
                { label: m.region, value: regionName },
                { label: m.to, value: game.name(data.place), tone: "you" },
              ]}
            />
            <p class="t-base body">{m.borderText}</p>
          {:else if tool === "person"}
            {#if persons.length}
              <Select
                label={m.whom}
                options={persons.map(({ person, party }) => ({
                  value: String(person.id),
                  label: party < 0 ? `${person.name}, ${m.leader}` : `${person.name}, ${partyName(party)}`,
                }))}
                value={String(value("person", persons[0]!.person.id))}
                onchange={set("person")}
              />
              <Chips
                label={m.names.person}
                options={m.ends.map((text, how) => ({ value: String(how), text, label: text }))}
                value={String(value("how", 1))}
                onchange={set("how")}
              />
            {:else}<p class="t-base muted">{i18n.m.power.noOne}</p>{/if}
          {:else if tool === "disaster"}
            <Chips
              label={m.disaster}
              options={m.disasters.map((text, kind) => ({ value: String(kind), text, label: text }))}
              value={String(value("disaster", 0))}
              onchange={set("disaster")}
            />
          {:else if tool === "conflict"}
            <Select
              label={m.against}
              options={[{ value: "", label: i18n.m.newGame.choose }, ...countries]}
              value={moved.against === undefined ? "" : String(moved.against)}
              onchange={(id) => id !== "" && set("against")(id)}
            />
            {#if conflicts.length}
              <Select
                label={m.ending}
                options={[
                  { value: "-1", label: i18n.m.newGame.choose },
                  ...conflicts.map((one) => ({
                    value: String(one.number),
                    label: `${saidOf(conflictOf(one.kind))}, ${game.name(one.place)}`,
                  })),
                ]}
                value={String(value("peace", -1))}
                onchange={set("peace")}
              />
            {/if}
          {:else if tool === "discovery"}
            <Slider
              label={m.gain}
              value={value("discovery", 50)}
              min={5}
              max={500}
              step={5}
              text={f.percent(value("discovery", 50) / 10, 1)}
              oninput={set("discovery")}
            />
          {:else if tool === "regime"}
            {@render regimes(data)}
          {:else if tool === "law" && law}
            <Select
              label={m.lawOf}
              options={laws.map((one) => ({ value: String(one.number), label: lawName(one.number) }))}
              value={String(law.number)}
              onchange={set("law")}
            />
            {#each law.parameters as parameter, at (parameter.id)}
              {const key = $derived(`law${law.number}.${at}`)}
              <Slider
                label={said(parameter.name)}
                value={value(key, parameter.start)}
                min={parameter.least}
                max={parameter.most}
                step={parameter.step}
                text={parameterText(parameter, value(key, parameter.start))}
                oninput={set(key)}
              />
            {/each}
          {:else if tool === "money"}
            <Slider
              label={m.amount}
              value={value("money", 1000)}
              min={100}
              max={Math.max(2000, Math.round(data.product / 1e7))}
              step={100}
              text={f.money(value("money", 1000) * 1e6, "USD")}
              oninput={set("money")}
            />
          {/if}
          <div class="end">
            <Card>
              <CardTitle title={m.foresee}>
                <Button size="small" busy={seeing} disabled={!wanted.length} onclick={foresee}>{m.see}</Button>
              </CardTitle>
              {#if seen}<KeyValues rows={result} />{:else}
                <p class="t-detail muted">{seeing ? m.seeing : m.seeText}</p>
              {/if}
            </Card>
            <Button
              variant="primary"
              size="large"
              full
              {busy}
              disabled={!wanted.length || game.pulse.advancing}
              onclick={apply}
            >
              {m.apply}
            </Button>
          </div>
        {/if}
      </Panel>
    </div>
  </main>
{/if}

<style>
  .page {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  nav {
    width: 320px;
    flex: none;
    padding: var(--space-20) var(--space-20) var(--space-20) var(--space-26);
    background: var(--panel);
    border-right: 1px solid var(--line);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }

  nav button {
    width: 100%;
    min-height: 50px;
    display: flex;
    align-items: center;
    gap: var(--space-12);
    padding: 0 var(--space-14);
    border: 0;
    border-radius: var(--radius-nav);
    background: none;
    color: inherit;
    text-align: left;
  }

  nav button:hover,
  nav button[aria-pressed="true"] {
    background: var(--raised);
  }

  nav p {
    margin-top: auto;
    padding-top: var(--space-16);
  }

  .stage {
    position: relative;
    flex: 1;
    min-width: 0;
  }

  .levels {
    position: absolute;
    left: 20px;
    bottom: 20px;
  }

  .end {
    margin-top: auto;
    padding-top: var(--space-12);
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  @media (max-width: 1500px) {
    nav {
      width: 250px;
    }
  }
</style>
