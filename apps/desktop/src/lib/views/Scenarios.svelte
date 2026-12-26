<script lang="ts">
  import { ask } from "../engine/client.ts";
  import {
    goalKinds,
    type Change,
    type Goal,
    type PastDay,
    type Scenario,
    type ScenarioCheck,
    type ScenarioRow,
    type Trial,
  } from "../engine/expansion.ts";
  import type { PlaceId } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { draft } from "../stores/draft.svelte.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { partyName, power } from "../stores/power.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Switch from "../ui/Switch.svelte";
  import TextField from "../ui/TextField.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import type { Tone } from "../ui/types.ts";
  import { aimText } from "../world/expansion.ts";
  import Heading from "../world/Heading.svelte";
  import { portrait } from "../world/text.ts";

  /** A world that somebody prepares, tries and shares (MOD-06). It is a small text with data, and never runs anything. */
  const m = $derived(i18n.m.expansion.editor);
  const f = $derived(format());
  const layers = ["countries", "borders", "blocs"] as const;
  type Layer = (typeof layers)[number];

  let days = $state.raw<PastDay[]>([]);
  let rows = $state.raw<ScenarioRow[]>([]);
  let folder = $state("");
  let blocs = $state.raw<{ number: number; name: string; members: string[] | "*" }[]>([]);
  let id = $state<string | null>(null);
  let scene = $state<Scenario>(blank());
  let layer = $state<Layer>("countries");
  let bloc = $state(4);
  let chosen = $state(0);
  let check = $state.raw<ScenarioCheck | null>(null);
  let trial = $state.raw<Trial | null>(null);
  let person = $state<{ given: string; family: string; female: boolean; age: number } | null>(null);
  let goal = $state<Goal | null>(null);
  let received = $state<string | null>(null);
  let removing = $state(false);

  function blank(): Scenario {
    const first = "2026-01-01";
    return {
      format: 1,
      name: i18n.m.expansion.editor.untitled,
      story: "",
      author: "",
      start: first,
      base: "today",
      changes: [],
      goals: [],
    };
  }
  const countries = $derived(game.info?.countries ?? []);
  const code = (at: number) => countries[at]?.code ?? "";
  const at = (wanted: string) => countries.findIndex((country) => country.code === wanted);
  const text = $derived(JSON.stringify(scene));
  const starts = $derived(
    scene.base === "today" ? ["2026-01-01", "2030-01-01", "2040-01-01", "2050-01-01"] : [scene.start],
  );
  const wrong = (why: unknown) => toasts.show((why as Error).message, { tone: "warning" });

  async function list() {
    const found = await ask("scenarios", {});
    [rows, folder] = [found.all, found.folder];
  }
  $effect(() => {
    if (!game.info) return;
    void list().catch(wrong);
    void ask("pastDays", {}).then((found) => (days = found));
    void ask("rules", {}).then((rules) => (power.rules ??= rules));
    void ask("worldRules", {}).then((rules) => {
      world.rules ??= rules;
      const pt = i18n.language === "pt-BR";
      blocs = (
        rules.organizations as unknown as { number: number; pt: string; en: string; members: string[] | "*" }[]
      ).map((one) => ({ number: one.number, name: pt ? one.pt : one.en, members: one.members }));
    });
    if (at("BR") >= 0) chosen = at("BR");
  });

  // The world is made and looked at a moment after the last change.
  $effect(() => {
    const [now, about] = [text, chosen];
    if (!game.info || !scene.name.trim()) return;
    let old = false;
    const later = setTimeout(() => {
      void ask("checkScenario", { text: now, country: about })
        .then((found) => !old && (check = found))
        .catch((why) => !old && wrong(why));
    }, 700);
    return () => {
      old = true;
      clearTimeout(later);
    };
  });
  // A trial goes on while the screen is open.
  $effect(() => {
    if (!trial?.running) return;
    const later = setTimeout(() => void ask("trial", {}).then((found) => (trial = found)), 500);
    return () => clearTimeout(later);
  });

  /** Only one change of each kind for each thing: a new one takes the place of the old one. */
  function put(change: Change | null, same: (one: Change) => boolean) {
    scene.changes = [...scene.changes.filter((one) => !same(one)), ...(change ? [change] : [])];
  }
  const of = <K extends Change["change"]>(
    kind: K,
    test: (one: Extract<Change, { change: K }>) => boolean = () => true,
  ) => scene.changes.filter((one): one is Extract<Change, { change: K }> => one.change === kind && test(one as never));

  const members = $derived.by(() => {
    const line = blocs.find((one) => one.number === bloc);
    const all = new Set(line?.members === "*" ? countries.map((one) => one.code!) : (line?.members ?? []));
    for (const one of of("bloc", (one) => one.bloc === bloc)) {
      if (one.joins) all.add(one.country);
      else all.delete(one.country);
    }
    return all;
  });
  const moved = $derived(of("border"));
  const war = $derived(of("war", (one) => one.one === code(chosen))[0]?.other ?? "");
  const regime = $derived(of("regime", (one) => one.country === code(chosen))[0]?.regime);
  const product = $derived(of("product", (one) => one.country === code(chosen))[0]?.percent ?? 100);
  const tones = $derived.by(() => {
    const found = new Map<number, Tone>();
    if (layer === "blocs") countries.forEach((one, place) => members.has(one.code!) && found.set(place, "positive"));
    else
      for (const change of scene.changes)
        for (const word of [read(change, "country"), read(change, "one")]) if (word) found.set(at(word), "warning");
    found.set(chosen, layer === "blocs" ? (members.has(code(chosen)) ? "positive" : "off") : "you");
    return found;
  });
  const read = (change: Change, key: string) => (change as unknown as Record<string, string | undefined>)[key];
  const regionPath = (region: number) => `${code(game.countryOf(region))}/${game.info!.regions[region]![0]}`;
  const held = $derived.by(() => {
    const names = new Map(game.info?.regions.map((_, region) => [regionPath(region), region]) ?? []);
    return new Map(moved.map((one) => [names.get(one.region) ?? -1, "you" as Tone]));
  });

  function pick(place: PlaceId) {
    const country = place.kind === "country" ? place.id : place.kind === "region" ? game.countryOf(place.id) : chosen;
    if (layer === "countries") chosen = country;
    else if (layer === "blocs") {
      const wanted = code(country);
      const line = blocs.find((one) => one.number === bloc);
      const usual = line?.members === "*" || (line?.members ?? []).includes(wanted);
      const joins = !members.has(wanted);
      put(
        joins === usual ? null : { change: "bloc", country: wanted, bloc, joins },
        (one) => one.change === "bloc" && one.bloc === bloc && one.country === wanted,
      );
    } else if (place.kind === "region") {
      const path = regionPath(place.id);
      const back = country === chosen || moved.some((one) => one.region === path && one.country === code(chosen));
      put(
        back ? null : { change: "border", region: path, country: code(chosen) },
        (one) => one.change === "border" && one.region === path,
      );
    }
  }

  async function open(row: ScenarioRow) {
    try {
      scene = await ask("scenario", { id: row.id });
      [id, trial] = [row.id, null];
    } catch (why) {
      wrong(why);
    }
  }
  function fresh() {
    [scene, id, trial] = [blank(), null, null];
  }
  async function save(): Promise<boolean> {
    try {
      ({ id } = await ask("saveScenario", { text, id }));
      await list();
      toasts.show(m.saved, { tone: "positive" });
      return true;
    } catch (why) {
      wrong(why);
      return false;
    }
  }
  async function play() {
    if (!(await save())) return;
    [draft.scenario, draft.base] = [id, null];
    location.hash = "/new";
  }
  async function run() {
    if (trial?.running) return void (trial = await ask("stopTrial", {}));
    try {
      const { problems } = await ask("tryScenario", { text });
      if (!problems.length) trial = await ask("trial", {});
    } catch (why) {
      wrong(why);
    }
  }
  async function copy() {
    await navigator.clipboard
      .writeText(JSON.stringify(scene, null, 2))
      .then(() => toasts.show(m.copied, { tone: "positive" }), wrong);
  }
  async function receive() {
    try {
      const { id: file } = await ask("saveScenario", { text: received ?? "" });
      received = null;
      await list();
      await open({ id: file, name: "" });
    } catch (why) {
      wrong(why);
    }
  }
  async function remove() {
    if (id) await ask("deleteScenario", { id }).catch(wrong);
    removing = false;
    fresh();
    await list();
  }

  const heads = $derived(of("head"));
  function putPerson() {
    if (!person) return;
    const country = code(chosen);
    put({ change: "head", country, ...person }, (one) => one.change === "head" && one.country === country);
    person = null;
  }
  /** Tenths of a percent in the file, and percents on the screen. The warming goes in thousandths of a degree. */
  const units = (kind: Goal["kind"]) => (kind === "warming" ? 1000 : 10);
  const usual: Record<Goal["kind"], [number, boolean, number, number]> = {
    inflation: [4, true, 0, 50],
    idle: [6, true, 1, 40],
    approval: [50, false, 5, 95],
    growth: [2, false, -5, 15],
    poverty: [10, true, 0, 90],
    peace: [0, false, 0, 0],
    bloc: [0, false, 0, 0],
    warming: [2, true, 1.4, 4],
    votes: [0, false, 0, 0],
  };
  function begin(kind: Goal["kind"]): Goal {
    const [value, below] = usual[kind];
    return {
      kind,
      country: kind === "warming" ? null : code(chosen),
      bloc: kind === "bloc" ? bloc : null,
      value: value * units(kind),
      below,
      years: 4,
      main: scene.goals.length === 0,
    };
  }
  const lines = $derived.by<{ text: string; state: 0 | 1 | 2 }[]>(() => {
    if (!check) return [];
    const { problems, faults, empty = 0, mayors = 0, leaderless = 0 } = check;
    return [
      ...problems.map((one) => ({
        text: fill(m.problem, { what: m.problems[one.what] ?? one.what }),
        state: 2 as const,
      })),
      faults.length
        ? { text: fill(m.accountsWrong, { count: faults.length }), state: 2 }
        : { text: m.accounts, state: 0 },
      empty ? { text: f.plural(m.headsMissing, empty), state: 1 } : { text: m.heads, state: 0 },
      mayors ? { text: f.plural(m.mayorsMissing, mayors), state: 1 } : { text: m.mayors, state: 0 },
      leaderless ? { text: f.plural(m.leadersMissing, leaderless), state: 1 } : { text: m.leaders, state: 0 },
    ];
  });
  const states = $derived([m.fine, m.missing, m.wrong]);
  const place = $derived(game.countryName(chosen));
  const options = $derived(
    countries
      .map((one, index) => ({ value: String(index), label: game.name(one) }))
      .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
  );
</script>

<div class="page">
  <Heading title={m.title} sub={m.sub}>
    <span class="buttons">
      <Button onclick={save}>{m.save}</Button>
      <Button onclick={run} disabled={!!check?.problems.length}>{trial?.running ? m.stop : m.test}</Button>
      <Button variant="primary" onclick={play} disabled={!!check?.problems.length}>{m.play}</Button>
    </span>
  </Heading>
  <main>
    <aside>
      <Select
        label={m.mine}
        options={[
          { value: "", label: m.fresh },
          ...rows.filter((row) => !row.problem).map((row) => ({ value: row.id, label: row.name })),
        ]}
        value={id ?? ""}
        onchange={(value) => {
          const row = rows.find((one) => one.id === value);
          if (row) void open(row);
          else fresh();
        }}
      />
      <TextField label={m.name} bind:value={scene.name} maxlength={60} />
      <TextField label={m.story} bind:value={scene.story} maxlength={600} />
      <TextField label={m.author} bind:value={scene.author} maxlength={60} />
      <Select
        label={m.base}
        options={[
          { value: "today", label: m.today },
          ...days.map((day) => ({ value: day.id, label: `${day.id}, ${i18n.language === "pt-BR" ? day.pt : day.en}` })),
        ]}
        value={scene.base}
        onchange={(base) => {
          const day = days.find((one) => one.id === base);
          [scene.base, scene.start] = [base, day ? asDate(day.start).toISOString().slice(0, 10) : "2026-01-01"];
        }}
      />
      <Select
        label={m.start}
        options={starts.map((day) => ({ value: day, label: f.date(new Date(`${day}T00:00:00Z`)) }))}
        value={scene.start}
        onchange={(day) => (scene.start = day)}
      />
      <CardTitle title={m.checks} />
      {#if !check}<p class="t-base muted">{m.checking}</p>{/if}
      <div>
        {#each lines as line (line.text)}
          <ItemRow
            title={line.text}
            tag={states[line.state]}
            tone={(["positive", "warning", "critical"] as const)[line.state]}
          />
        {/each}
      </div>
      {#if trial?.running}
        <Meter label={m.testing} value={trial.done ?? 0} text={f.percent(trial.done ?? 0)} tone="you" />
      {/if}
      <div class="buttons end">
        <Button size="small" onclick={copy}>{m.copy}</Button>
        <Button size="small" onclick={() => (received = "")}>{m.receive}</Button>
        {#if id}<Button size="small" onclick={() => (removing = true)}>{m.remove}</Button>{/if}
      </div>
      <p class="t-caption muted folder">{fill(m.folder, { folder })}</p>
    </aside>
    <div class="middle">
      <div class="stage">
        <WorldMap label={i18n.m.world.map} {tones} held={layer === "borders" ? held : undefined} onpick={pick} />
        <div class="at top">
          <Panel kind="float">
            <Chips
              label={m.title}
              options={layers.map((value) => ({ value, text: m.layers[value], label: m.layers[value] }))}
              value={layer}
              onchange={(value) => (layer = value)}
            />
            <p class="t-caption muted">{m.hints[layer]}</p>
          </Panel>
        </div>
        <div class="at side">
          <Panel kind="float" width={340}>
            {#if layer === "blocs"}
              <Select
                label={m.bloc}
                options={blocs.map((one) => ({ value: String(one.number), label: one.name }))}
                value={String(bloc)}
                onchange={(value) => (bloc = Number(value))}
              />
              <p class="t-base">{f.plural(m.members, members.size)}</p>
            {:else}
              <Select
                label={layer === "borders" ? m.receives : fill(m.country, { place })}
                {options}
                value={String(chosen)}
                onchange={(value) => (chosen = Number(value))}
              />
              {#if layer === "borders"}
                <p class="t-base">{f.plural(m.moved, moved.length)}</p>
              {:else}
                <Slider
                  label={m.product}
                  value={product}
                  min={20}
                  max={300}
                  step={5}
                  text={f.percent(product)}
                  oninput={(percent) =>
                    put(
                      percent === 100 ? null : { change: "product", country: code(chosen), percent },
                      (one) => one.change === "product" && one.country === code(chosen),
                    )}
                />
                <Select
                  label={m.regime}
                  options={[
                    { value: "", label: m.asBase },
                    ...m.regimes.map((label, value) => ({ value: String(value), label })),
                  ]}
                  value={regime === undefined ? "" : String(regime)}
                  onchange={(value) =>
                    put(
                      value === "" ? null : { change: "regime", country: code(chosen), regime: Number(value) },
                      (one) => one.change === "regime" && one.country === code(chosen),
                    )}
                />
                <Select
                  label={m.war}
                  options={[{ value: "", label: m.nobody }, ...options.filter((one) => Number(one.value) !== chosen)]}
                  value={war ? String(at(war)) : ""}
                  onchange={(value) =>
                    put(
                      value === "" ? null : { change: "war", one: code(chosen), other: code(Number(value)) },
                      (one) => one.change === "war" && one.one === code(chosen),
                    )}
                />
              {/if}
            {/if}
          </Panel>
        </div>
      </div>
      <div class="cards">
        <Card>
          <CardTitle title={m.people}>
            <Button size="small" onclick={() => (person = { given: "", family: "", female: true, age: 52 })}>
              {m.newOne}
            </Button>
          </CardTitle>
          {#each heads as one (one.country)}
            <ItemRow
              title={`${one.given} ${one.family}`}
              text={`${fill(i18n.m.expansion.shared.head, { place: countries[at(one.country)] ? game.name(countries[at(one.country)]!) : one.country })}, ${one.age}`}
            >
              <Button
                size="small"
                onclick={() => put(null, (other) => other.change === "head" && other.country === one.country)}
              >
                {m.takeOut}
              </Button>
            </ItemRow>
          {:else}<p class="t-base muted">{m.noPeople}</p>{/each}
          {#if check?.head}
            <PersonRow
              person={portrait(check.head)}
              name={check.head.name}
              role={fill(i18n.m.expansion.shared.head, { place })}
            />
          {/if}
        </Card>
        <Card>
          <CardTitle title={fill(m.parties, { place })} />
          {#each check?.parties ?? [] as party, index (index)}
            {const put_ = $derived(of("party", (one) => one.country === code(chosen) && one.at === index)[0])}
            <Slider
              label={partyName(party.kind)}
              value={put_ ? put_.liked / 10 : party.liked}
              max={90}
              text={f.percent(put_ ? put_.liked / 10 : party.liked)}
              oninput={(liked) =>
                put(
                  { change: "party", country: code(chosen), at: index, liked: Math.round(liked * 10) },
                  (one) => one.change === "party" && one.country === code(chosen) && one.at === index,
                )}
            />
          {/each}
        </Card>
        <Card>
          <CardTitle title={m.goals}>
            <Button size="small" disabled={scene.goals.length >= 8} onclick={() => (goal = begin("inflation"))}>
              {m.newOne}
            </Button>
          </CardTitle>
          {#each check?.quest?.aims ?? [] as aim, index (index)}
            <ItemRow
              title={aimText(aim)}
              text={aim.years ? f.plural(m.lasts, aim.years) : m.once}
              tag={aim.main ? m.main : m.extra}
              tone={aim.main ? "you" : "muted"}
            >
              <Button size="small" onclick={() => (scene.goals = scene.goals.filter((_, other) => other !== index))}>
                {m.takeOut}
              </Button>
            </ItemRow>
          {:else}<p class="t-base muted">{m.noGoals}</p>{/each}
        </Card>
        {#if trial?.answer}
          {const answer = $derived(trial.answer)}
          <Card>
            <CardTitle title={m.result} />
            <p class="t-base body">
              {answer.faults.length
                ? fill(m.accountsWrong, { count: answer.faults.length })
                : fill(m.resultFine, { date: f.date(asDate(answer.day)) })}
            </p>
            {#each m.counts as label, index (label)}
              <ItemRow title={label} tag={f.number(answer.counts[index] ?? 0)} tone="muted" />
            {/each}
            {#each answer.quest?.aims ?? [] as aim, index (index)}
              <ItemRow
                title={aimText(aim)}
                tag={aim.done === null ? m.notYet : fill(m.reached, { date: f.date(asDate(aim.done)) })}
                tone={aim.done === null ? "warning" : "positive"}
              />
            {/each}
          </Card>
        {/if}
      </div>
    </div>
  </main>
</div>

<Dialog open={person !== null} title={fill(m.person, { place })} onclose={() => (person = null)}>
  {#if person}
    <Select
      label={i18n.m.expansion.shared.country}
      {options}
      value={String(chosen)}
      onchange={(value) => (chosen = Number(value))}
    />
    <TextField label={m.given} bind:value={person.given} maxlength={24} />
    <TextField label={m.family} bind:value={person.family} maxlength={24} />
    <Chips
      label={m.people}
      options={[
        { value: "w" as const, label: m.woman },
        { value: "m" as const, label: m.man },
      ]}
      value={person.female ? "w" : "m"}
      onchange={(value) => person && (person.female = value === "w")}
    />
    <Slider
      label={m.age}
      value={person.age}
      text={String(person.age)}
      min={25}
      max={90}
      oninput={(age) => person && (person.age = age)}
    />
  {/if}
  {#snippet actions()}
    <Button onclick={() => (person = null)}>{m.cancel}</Button>
    <Button variant="primary" disabled={!person?.given.trim() || !person?.family.trim()} onclick={putPerson}>
      {m.put}
    </Button>
  {/snippet}
</Dialog>
<Dialog open={goal !== null} title={m.addGoal} onclose={() => (goal = null)}>
  {#if goal}
    {const [, , least, most] = $derived(usual[goal.kind])}
    <Select
      label={m.goalWhat}
      options={goalKinds.map((value, index) => ({ value, label: m.kindNames[index]! }))}
      value={goal.kind}
      onchange={(kind) => (goal = begin(kind))}
    />
    {#if goal.kind !== "warming"}
      <Select
        label={m.goalWhere}
        {options}
        value={String(at(goal.country ?? ""))}
        onchange={(value) => goal && (goal.country = code(Number(value)))}
      />
    {/if}
    {#if goal.kind === "bloc"}
      <Select
        label={m.bloc}
        options={blocs.map((one) => ({ value: String(one.number), label: one.name }))}
        value={String(goal.bloc)}
        onchange={(value) => goal && (goal.bloc = Number(value))}
      />
    {/if}
    {#if most > least}
      {const unit = $derived(units(goal.kind))}
      <Slider
        label={m.goalValue}
        value={(goal.value ?? 0) / unit}
        min={least}
        max={most}
        step={goal.kind === "warming" ? 0.1 : 0.5}
        text={f.number((goal.value ?? 0) / unit, 1)}
        oninput={(value) => goal && (goal.value = Math.round(value * unit))}
      />
    {/if}
    <Slider
      label={m.goalYears}
      value={goal.years}
      text={goal.years ? f.plural(m.lasts, goal.years) : m.once}
      min={0}
      max={30}
      oninput={(years) => goal && (goal.years = years)}
    />
    <Switch label={m.goalMain} checked={goal.main ?? false} onchange={(main) => goal && (goal.main = main)} />
  {/if}
  {#snippet actions()}
    <Button onclick={() => (goal = null)}>{m.cancel}</Button>
    <Button
      variant="primary"
      onclick={() => {
        if (goal) scene.goals = [...scene.goals, $state.snapshot(goal)];
        goal = null;
      }}
    >
      {m.add}
    </Button>
  {/snippet}
</Dialog>
<Dialog open={received !== null} title={m.receive} onclose={() => (received = null)}>
  <p class="t-base body">{m.receiveText}</p>
  <textarea aria-label={m.receive} rows="8" bind:value={received} spellcheck="false"></textarea>
  {#snippet actions()}
    <Button onclick={() => (received = null)}>{m.cancel}</Button>
    <Button variant="primary" disabled={!received?.trim()} onclick={receive}>{m.receiveDo}</Button>
  {/snippet}
</Dialog>
<Dialog open={removing} title={scene.name} onclose={() => (removing = false)}>
  <p class="t-base body">{m.removeText}</p>
  {#snippet actions()}
    <Button onclick={() => (removing = false)}>{m.keep}</Button>
    <Button variant="danger" onclick={remove}>{m.remove}</Button>
  {/snippet}
</Dialog>

<style>
  .page {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  main {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  aside {
    width: 420px;
    flex: none;
    border-right: 1px solid var(--line);
    padding: var(--space-20) var(--space-26) var(--space-20) var(--space-40);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  aside > :global(*) {
    flex: none;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .end {
    margin-top: auto;
  }

  .folder {
    overflow-wrap: anywhere;
  }

  .middle {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .stage {
    position: relative;
    flex: 6 1 0;
    min-height: 330px;
    overflow: hidden;
  }

  .at {
    position: absolute;
    top: 18px;
  }

  .top {
    left: 18px;
    max-width: 45%;
  }

  .side {
    right: 18px;
  }

  .cards {
    flex: 5 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: var(--space-16) var(--space-20);
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--gap-cards);
    border-top: 1px solid var(--line);
  }

  textarea {
    width: 100%;
    resize: vertical;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-field);
    background: var(--bg);
    color: var(--ink);
    font: inherit;
    padding: var(--space-10);
  }

  @media (max-width: 1500px) {
    aside {
      width: 330px;
      padding-left: var(--space-20);
    }
  }
</style>
