<script lang="ts">
  import { wish, ask } from "../engine/client.ts";
  import type { Hello, Member } from "../engine/expansion.ts";
  import type { Answers } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { shared } from "../stores/shared.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Select from "../ui/Select.svelte";
  import Switch from "../ui/Switch.svelte";
  import TextField from "../ui/TextField.svelte";
  import type { Tone } from "../ui/types.ts";
  import { treatyOf } from "../world/affairs.ts";
  import { paceText } from "../world/expansion.ts";
  import Heading from "../world/Heading.svelte";
  import { told } from "../world/horizon.ts";
  import { portrait } from "../world/text.ts";
  import Whisper from "../world/Whisper.svelte";

  /** One world for several people: who is in it, what they say and what they agree on (MOD-07). */
  const m = $derived(i18n.m.expansion.shared);
  const ways = $derived(i18n.m.ways.room);
  const f = $derived(format());
  const room = $derived(shared.room);
  const { worlds } = $derived(shared);
  const tones: Tone[] = ["party-1", "positive", "warning", "party-2", "critical", "party-3"];
  const toneOf = (member: number): Tone => (member === room?.me ? "you" : tones[member % tones.length]!);
  let text = $state("");
  let end = $state<HTMLElement>();
  let offering = $state<{ to: number; treaty: number; text: string } | null>(null);
  let joining = $state<{
    address: string;
    code: string;
    name: string;
    country: number;
    number: number;
    role: number;
  } | null>(null);
  let hello = $state.raw<Hello | null>(null);
  let person = $state.raw<Answers["invent"] | null>(null);
  let hosting = $state<{ name: string; code: string; most: number; me: string; near: boolean } | null>(null);
  let problem = $state("");

  $effect(() => {
    void shared.load().then(() => shared.look());
    void ask("worldRules", {}).then((rules) => (world.rules ??= rules));
  });
  $effect(() => {
    if (worlds.now === null) return;
    const beat = setInterval(() => void shared.look(), 2500);
    return () => clearInterval(beat);
  });
  $effect(() => {
    void room?.lines.at(-1)?.number;
    end?.scrollIntoView({ block: "end" });
  });

  const players = $derived((room?.people ?? []).filter((one) => one.person || one.member === 0));
  const held = $derived(
    new Map(players.filter((one) => one.governs !== null).map((one) => [one.governs!, toneOf(one.member)])),
  );
  const nameOf = (member: number) => room?.people.find((one) => one.member === member)?.name ?? "";
  const placeOf = (one: Member) => (one.place ? game.name(one.place) : "");
  const presence = (one: Member): [string, Tone] =>
    one.here ? [m.here, "positive"] : one.away && one.governs !== null ? [m.away, "warning"] : [m.offline, "muted"];
  const countries = $derived(
    (game.info?.countries ?? [])
      .map((one, id) => ({ value: String(id), label: game.name(one) }))
      .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
  );
  const treaty = (kind: number) => told(treatyOf(kind));
  const words = (why: unknown) => {
    const text = (why as Error).message;
    return m.errors[text] ?? text;
  };

  async function say() {
    if (await shared.ask({ table: "do", deed: { do: "say", text } })) text = "";
  }
  async function find() {
    problem = "";
    try {
      hello = await wish<Hello>({ table: "hello", address: joining!.address });
      await another();
    } catch (why) {
      problem = words(why);
    }
  }
  async function another() {
    joining!.number += 1;
    person = await ask("invent", { country: joining!.country, number: joining!.number, female: null });
  }
  /** The largest city of the country, where whoever governs it lives. */
  async function homeOf(country: number): Promise<number> {
    const places = await game.places();
    const [from, to] = game.info!.countries[country]!.towns;
    let [town, most] = [from, 0];
    for (let i = 0; i < places.count; i++) {
      const here = places.town[i]!;
      if (here >= from && here < to && places.people[i]! > most) [town, most] = [here, places.people[i]!];
    }
    return town;
  }
  async function join() {
    if (!joining || !person || !hello) return;
    const { address, code, name, country, role } = joining;
    // Who governs, who is against, and who writes or commands without a vote.
    const office = [null, "head", "legislator", null, null][role] ?? null;
    const character = {
      ...{ given: person.given, family: person.family, female: person.female, traits: person.traits },
      ...{ birth: hello.day - Math.round(Math.max(38, person.age + 14) * 365.25), mortal: true, office },
      town: await homeOf(country),
    };
    if (!(await shared.move({ table: "join", address, code, name, character, role }))) return;
    joining = null;
    if (role > 2) await ask("tale", { tale: "live", way: role === 3 ? 3 : 1 }).catch(() => {});
  }
  async function host() {
    if (hosting && (await shared.move({ table: "host", ...$state.snapshot(hosting) }))) hosting = null;
  }
  const order = (order: Extract<Parameters<typeof shared.ask>[0], { table: "order" }>["order"], done?: string) =>
    shared.ask({ table: "order", order }, done);
</script>

<div class="page">
  <Heading title={m.title} sub={m.sub}>
    <span class="buttons">
      <Button
        onclick={() => {
          [hello, person, problem] = [null, null, ""];
          joining = {
            address: "",
            code: "",
            name: "",
            country: Math.max(0, game.info?.countries.findIndex((one) => one.code === "BR") ?? 0),
            number: 0,
            role: 1,
          };
        }}
      >
        {m.enter}
      </Button>
      <Button
        variant="primary"
        disabled={worlds.hosting !== null || worlds.now !== null}
        onclick={() => (hosting = { name: "", code: "", most: 12, me: "", near: true })}
      >
        {m.create}
      </Button>
    </span>
  </Heading>
  <main>
    <aside>
      <CardTitle title={m.worlds} />
      {#if worlds.hosting && !worlds.all.some((one) => one.address === worlds.hosting?.address)}
        <div class={["world", { on: worlds.now === worlds.hosting.address }]}>
          <strong class="t-row">{room?.world ?? m.hosted}</strong>
          <span class="t-caption you">{m.hosted}</span>
          <span class="t-detail body">
            {fill(m.tell, {
              address: worlds.hosting.near
                ? `${worlds.hosting.here[0] ?? "127.0.0.1"}:${worlds.hosting.port}`
                : worlds.hosting.address,
            })}
          </span>
        </div>
      {/if}
      {#each worlds.all as one (one.address)}
        <div class={["world", { on: worlds.now === one.address }]}>
          <strong class="t-row">{one.world}</strong>
          <span class="t-caption muted">{fill(m.asName, { name: one.name })}, {one.address}</span>
          {#if worlds.now === one.address}<span class="t-caption you">{m.you}</span>{:else}
            <span class="buttons">
              <Button
                size="small"
                busy={shared.busy}
                onclick={() => shared.move({ table: "enter", address: one.address })}
              >
                {m.known}
              </Button>
              <Button size="small" onclick={() => shared.move({ table: "forget", address: one.address })}>
                {m.forget}
              </Button>
            </span>
          {/if}
        </div>
      {/each}
      <p class="t-detail muted end">{m.need} {m.plain}</p>
    </aside>
    {#if !room}
      <section class="empty"><EmptyState title={m.none} text={m.noneText} icon="population" /></section>
    {:else}
      <div class="middle">
        <div class="stage">
          <WorldMap label={i18n.m.world.map} tones={held} />
          <div class="at top">
            <Panel kind="float">
              <div class="stack">
                <strong class="t-title-side">{room.world}</strong>
                <span class="t-base muted">
                  {f.date(asDate(room.day))}, {room.paused ? m.paused : paceText(room.paces[room.pace]!)}
                </span>
                <span class="t-base">{fill(m.people, { count: room.people.length, most: room.most })}</span>
              </div>
            </Panel>
          </div>
          <div class="at bottom">
            <Panel kind="float">
              <div class="stack">
                <strong class="t-row">{m.vote}</strong>
                <Chips
                  label={m.vote}
                  options={room.paces.map((seconds, pace) => ({
                    value: String(pace),
                    label: room.votes[pace]
                      ? `${paceText(seconds)}, ${f.plural(m.votes, room.votes[pace])}`
                      : paceText(seconds),
                  }))}
                  value={String(room.mine ?? room.pace)}
                  onchange={(pace) => shared.ask({ table: "do", deed: { do: "pace", pace: Number(pace) } })}
                />
                <span class="t-caption muted">{m.voteText}</span>
              </div>
            </Panel>
          </div>
        </div>
        <div class="people">
          {#each players as one (one.member)}
            {const [now, tone] = $derived(presence(one))}
            <article class={{ me: one.member === room.me }}>
              {#if one.person}
                <PersonRow
                  person={portrait(one.person)}
                  name={one.name}
                  role={one.governs !== null
                    ? fill(m.head, { place: placeOf(one) })
                    : [ways.roles[one.role], placeOf(one)].filter(Boolean).join(", ") || m.noOffice}
                  state={one.here ? now : undefined}
                  note={one.here ? undefined : now}
                  {tone}
                  ring={toneOf(one.member)}
                />
              {:else}<ItemRow title={one.name} text={m.watching} tag={now} {tone} />{/if}
              <span class="buttons">
                {#if one.member !== room.me && one.governs !== null && room.people.find((other) => other.member === room.me)?.governs !== null}
                  <Button size="small" onclick={() => (offering = { to: one.member, treaty: 1, text: "" })}>
                    {m.propose}
                  </Button>
                {/if}
                {#if room.host && one.member !== 0}
                  <Button size="small" onclick={() => order({ do: "mute", member: one.member, on: !one.muted })}>
                    {one.muted ? m.unmute : m.mute}
                  </Button>
                  <Button size="small" onclick={() => order({ do: "ban", member: one.member, on: true })}>
                    {m.ban}
                  </Button>
                {/if}
              </span>
            </article>
          {/each}
        </div>
      </div>
      <Panel width={400} label={m.talk}>
        <CardTitle title={m.talk} />
        <div class="lines" role="log">
          {#each room.lines as line (line.number)}
            <p class="t-base">
              <strong style:color="var(--{toneOf(line.seat)})">{nameOf(line.seat)}</strong>
              {line.text}
              {#if room.host}
                <button type="button" class="t-caption muted" onclick={() => order({ do: "erase", line: line.number })}>
                  {m.erase}
                </button>
              {/if}
            </p>
          {:else}<p class="t-base muted">{m.noTalk}</p>{/each}
          <span bind:this={end}></span>
        </div>
        <Whisper {room} address={worlds.now ?? ""} />
        <CardTitle title={m.offers} />
        {#each room.offers as one (one.number)}
          {const mine = $derived(one.from === room.me)}
          <div class="offer">
            <ItemRow
              title={fill(mine ? m.to : m.from, { name: nameOf(mine ? one.to : one.from), treaty: treaty(one.treaty) })}
              text={[one.text, fill(m.until, { date: f.date(asDate(one.until)) })].filter(Boolean).join(". ")}
            />
            <span class="buttons">
              {#if !mine}
                <Button
                  size="small"
                  variant="primary"
                  busy={shared.busy}
                  onclick={() =>
                    shared.ask({ table: "do", deed: { do: "answer", number: one.number, yes: true } }, m.signed)}
                >
                  {m.accept}
                </Button>
              {/if}
              <Button
                size="small"
                busy={shared.busy}
                onclick={() => shared.ask({ table: "do", deed: { do: "answer", number: one.number, yes: false } })}
              >
                {mine ? m.withdraw : m.refuse}
              </Button>
            </span>
          </div>
        {:else}<p class="t-base muted">{m.noOffers}</p>{/each}
        <form
          onsubmit={(event) => {
            event.preventDefault();
            void say();
          }}
        >
          <TextField label={m.write} bind:value={text} maxlength={280} />
          <Button full disabled={!text.trim()} busy={shared.busy} onclick={say}>{m.send}</Button>
          <Button variant="primary" size="large" full href="#/world">{m.open}</Button>
          <span class="buttons">
            {#if room.host}
              <Button size="small" onclick={() => order({ do: "pause", on: !room.paused })}>
                {room.paused ? m.resume : m.pause}
              </Button>
              <Button size="small" onclick={() => order({ do: "copy" }, m.copied)}>{m.copy}</Button>
              <Button size="small" onclick={() => shared.move({ table: "close" })}>{m.close}</Button>
            {:else}
              <Button size="small" onclick={() => shared.move({ table: "leave" })}>{m.leave}</Button>
            {/if}
          </span>
        </form>
      </Panel>
    {/if}
  </main>
</div>

<Dialog open={joining !== null} title={m.joinTitle} onclose={() => (joining = null)}>
  {#if joining}
    <TextField label={m.address} hint={m.addressHint} bind:value={joining.address} maxlength={120} />
    {#if hello}
      <p class="t-base you">
        {fill(m.found, { world: hello.world, count: hello.people, most: hello.most, date: f.date(asDate(hello.day)) })}
      </p>
      <TextField label={m.code} bind:value={joining.code} maxlength={60} />
      <TextField label={m.name} hint={m.nameHint} bind:value={joining.name} maxlength={20} />
      <Select
        label={m.country}
        options={countries}
        value={String(joining.country)}
        onchange={(value) => {
          joining!.country = Number(value);
          void another();
        }}
      />
      <Select
        label={ways.role}
        options={ways.roles.map((label, role) => ({ value: String(role), label }))}
        value={String(joining.role)}
        onchange={(role) => (joining!.role = Number(role))}
      />
      {#if person}
        <ItemRow
          title={fill(m.character, { name: `${person.given} ${person.family}`, age: Math.max(38, person.age + 14) })}
        >
          <Button size="small" onclick={another}>{m.another}</Button>
        </ItemRow>
      {/if}
    {/if}
    {#if problem}<p class="t-base warn" role="alert">{problem}</p>{/if}
    <p class="t-detail muted">{m.plain}</p>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (joining = null)}>{i18n.m.expansion.editor.cancel}</Button>
    {#if hello}
      <Button
        variant="primary"
        busy={shared.busy}
        disabled={!joining?.code || !joining?.name || !person}
        onclick={join}
      >
        {m.join}
      </Button>
    {:else}<Button variant="primary" disabled={!joining?.address.trim()} onclick={find}>{m.find}</Button>{/if}
  {/snippet}
</Dialog>
<Dialog open={hosting !== null} title={m.hostTitle} onclose={() => (hosting = null)}>
  <p class="t-base body">{game.open ? m.hostText : m.hostNone}</p>
  {#if hosting && game.open}
    <TextField label={m.worldName} bind:value={hosting.name} maxlength={40} />
    <TextField label={m.code} bind:value={hosting.code} maxlength={60} />
    <TextField label={m.name} hint={m.nameHint} bind:value={hosting.me} maxlength={20} />
    <Select
      label={m.most}
      options={[2, 4, 8, 12, 20, 40].map((count) => ({ value: String(count), label: String(count) }))}
      value={String(hosting.most)}
      onchange={(value) => (hosting!.most = Number(value))}
    />
    <Switch label={m.near} hint={m.nearHint} checked={hosting.near} onchange={(near) => (hosting!.near = near)} />
    <p class="t-detail muted">{m.plain}</p>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (hosting = null)}>{i18n.m.expansion.editor.cancel}</Button>
    <Button
      variant="primary"
      busy={shared.busy}
      disabled={!game.open || !hosting?.name.trim() || (hosting?.code.length ?? 0) < 6 || !hosting?.me}
      onclick={host}
    >
      {m.host}
    </Button>
  {/snippet}
</Dialog>
<Dialog
  open={offering !== null}
  title={fill(m.proposeTo, { name: nameOf(offering?.to ?? 0) })}
  onclose={() => (offering = null)}
>
  {#if offering}
    <Select
      label={m.treaty}
      options={[1, 2, 3, 4, 5].map((kind) => ({ value: String(kind), label: treaty(kind) }))}
      value={String(offering.treaty)}
      onchange={(value) => (offering!.treaty = Number(value))}
    />
    <TextField label={m.message} bind:value={offering.text} maxlength={280} />
  {/if}
  {#snippet actions()}
    <Button onclick={() => (offering = null)}>{i18n.m.expansion.editor.cancel}</Button>
    <Button
      variant="primary"
      busy={shared.busy}
      onclick={async () => {
        if (offering && (await shared.ask({ table: "do", deed: { do: "propose", ...$state.snapshot(offering) } })))
          offering = null;
      }}
    >
      {m.propose}
    </Button>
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
    width: 360px;
    flex: none;
    border-right: 1px solid var(--line);
    padding: var(--space-20) var(--space-20) var(--space-20) var(--space-40);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  .world,
  article {
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
    padding: var(--space-12) var(--space-14);
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    overflow-wrap: anywhere;
  }

  .on,
  .me {
    background: var(--raised);
  }

  .me {
    border-color: var(--you);
  }

  .you {
    color: var(--you);
  }

  .warn {
    color: var(--warning);
  }

  .end {
    margin-top: auto;
  }

  .empty {
    flex: 1;
    display: grid;
    place-items: center;
  }

  .middle {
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

  .at {
    position: absolute;
    left: 18px;
    max-width: calc(100% - 36px);
  }

  .top {
    top: 16px;
  }

  .bottom {
    bottom: 16px;
  }

  .people {
    flex: none;
    max-height: 44%;
    overflow-y: auto;
    padding: var(--space-16) var(--space-18);
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    gap: var(--gap-cards);
    border-top: 1px solid var(--line);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .lines {
    flex: 1;
    min-height: 90px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
  }

  .lines p {
    border-top: 1px solid var(--line);
    padding-top: var(--space-8);
    overflow-wrap: anywhere;
  }

  .lines strong {
    display: block;
  }

  .lines button {
    border: 0;
    background: none;
    padding: 0;
    text-decoration: underline;
  }

  .offer,
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  @media (max-width: 1500px) {
    aside {
      width: 280px;
      padding-left: var(--space-20);
    }
  }
</style>
