<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { NetworkDetails, PostInfo } from "../engine/institutions.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import { partyName, power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Chips from "../ui/Chips.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Figure from "../ui/Figure.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import SegmentedBar from "../ui/SegmentedBar.svelte";
  import Select from "../ui/Select.svelte";
  import Table from "../ui/Table.svelte";
  import Tag from "../ui/Tag.svelte";
  import type { Tone } from "../ui/types.ts";
  import Bars from "../world/Bars.svelte";
  import Chat from "../world/Chat.svelte";
  import Figures from "../world/Figures.svelte";
  import { subjects, tagOf, told } from "../world/institutions.ts";
  import Rumours from "../world/Rumours.svelte";
  import { ago, date, people, portrait } from "../world/text.ts";

  /** The account of the player: what they write, what comes back, and what is not true (MID-05, MID-06, MID-07, MID-09). */
  const m = $derived(i18n.m.institutions.network);
  const f = $derived(format());
  let data = $state.raw<NetworkDetails | null>(null);
  let empty = $state(false);
  let [kind, tone, about, days] = $state([0, 0, 0, 0]);
  let tab = $state("0");
  let expected = $state.raw<{ moods: number[]; risk: number } | null>(null);
  const followData = follow<NetworkDetails>(
    (found) => ([data, empty] = [found, false]),
    () => (empty = true),
  );
  $effect(() => {
    void [game.day, power.changed];
    if (game.speedNow > 5) void game.month;
    followData("network", () => ask("network", {}));
  });
  const followPost = follow<{ moods: number[]; risk: number }>((found) => (expected = found));
  $effect(() => {
    void [game.month, power.changed];
    const question = { kind, tone, about };
    followPost(JSON.stringify(question), () => ask("postPreview", question));
  });
  const WAITS = [0, 1, 3, 7];
  const mean = $derived((expected?.moods ?? []).reduce((sum, one) => sum + one, 0) / 8);
  const shade = (value: number): Tone => (value > 0.2 ? "positive" : value < -0.2 ? "critical" : "muted");
  const handle = (name: string) =>
    `@${name
      .normalize("NFD")
      .replace(/[^a-zA-Z]/g, "")
      .toLowerCase()}`;
  const words = (post: PostInfo) => fill(m.mine[post.tone] ?? "", { about: m.abouts[post.about]!.toLocaleLowerCase() });
  /** Who is for, does not mind and is against, by what each group thinks. */
  const split = $derived.by(() => {
    const all = data?.opinion ?? [];
    const good = all.filter((one) => one > 4).length;
    const bad = all.filter((one) => one < -4).length;
    return [good, all.length - good - bad, bad].map((count) => (count * 100) / Math.max(1, all.length));
  });
  const send = () => institutions.do({ watch: "post", kind, tone, about, days }, days ? m.scheduled : m.published);
  const texts = (list: readonly { pt: string; en: string }[] | undefined) =>
    (list ?? []).map((one, at) => ({ value: String(at), text: told(one), label: told(one) }));
</script>

{#if empty}
  <div class="alone"><EmptyState main title={m.title} text={i18n.m.person.nobodyText} icon="news" /></div>
{:else if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else}
  {const loved = $derived(data.opinion.map((one, at) => ({ one: Math.abs(one), at })).sort((a, b) => b.one - a.one)[0])}
  <Panel width={380} label={m.write}>
    <div class="me">
      <Portrait person={portrait(data.person)} name={data.person.name} size={86} ring="you" silent />
      <div>
        <h1 class="t-title-side">{data.person.name}</h1>
        <p class="t-base muted">{handle(data.person.name)}</p>
      </div>
    </div>
    <Figures>
      <Figure
        label={m.followers}
        value={f.compact(data.followers)}
        change={`+${f.compact(Math.max(0, data.followers - data.before))}`}
        changeTone="positive"
      />
      <Figure label={m.reach} value={f.compact(data.followers * 2.6)} />
    </Figures>
    <KeyValues
      rows={[
        { label: m.care, value: f.percent(data.bots, 1) },
        { label: m.reacts, value: i18n.m.lists.groups[loved?.at ?? 0]! },
        { label: m.posts, value: f.number(data.posts.length) },
      ]}
    />
    <CardTitle title={m.write} />
    <Select
      label={m.about}
      options={m.abouts.map((label, at) => ({ value: String(at), label }))}
      value={String(about)}
      onchange={(value) => (about = Number(value))}
    />
    <Chips
      label={m.kind}
      options={texts(institutions.rules?.posts)}
      value={String(kind)}
      onchange={(value) => (kind = Number(value))}
    />
    <Chips
      label={m.tone}
      options={texts(institutions.rules?.tones)}
      value={String(tone)}
      onchange={(value) => (tone = Number(value))}
    />
    <Chips
      label={m.when}
      options={WAITS.map((wait, at) => ({ value: String(wait), text: m.whens[at]!, label: m.whens[at]! }))}
      value={String(days)}
      onchange={(value) => (days = Number(value))}
    />
    {#if expected}
      <div class="box">
        <CardTitle title={m.expected} small note={fill(m.twist, { value: f.percent(expected.risk) })} />
        <strong class="t-row" style:color="var(--{shade(mean) === 'muted' ? 'ink' : shade(mean)})">
          {fill(m.country, { value: f.signed(mean) })}
        </strong>
        {#if data.tired > 1}<p class="t-detail muted">{m.tired}</p>{/if}
      </div>
    {/if}
    <Button variant="primary" full busy={institutions.busy} onclick={send}>{days ? m.schedule : m.publish}</Button>
  </Panel>
  <section class="feed" aria-label={m.title}>
    {#if data.live}
      <div class="live">
        <div class="stage">
          <Portrait person={portrait(data.person)} name={data.person.name} shape="photo" size={300} height={330} />
          <span class="tags">
            <Tag text={m.live} tone="critical" />
            <Tag text={fill(m.watching, { people: people(data.live.watching) })} />
          </span>
        </div>
        <div class="asks">
          {#each data.live.asks.slice(0, data.live.said + 1) as ask, at (at)}
            <p class={["t-row", { now: at === data.live.said }]}>{m.asks[ask]}</p>
          {/each}
          {#each m.answers as label, choice (choice)}
            <Button
              variant={choice === 0 ? "primary" : "secondary"}
              busy={institutions.busy}
              onclick={() => institutions.do({ watch: "answer", choice }, m.answered)}
            >
              {label}
            </Button>
          {/each}
          <Button variant="quiet" onclick={() => institutions.do({ watch: "endLive" })}>{m.end}</Button>
        </div>
      </div>
    {/if}
    <Chips
      label={m.title}
      options={m.tabs.map((text, at) => ({ value: String(at), text, label: text }))}
      value={tab}
      onchange={(value) => (tab = value)}
    />
    {#if tab === "0"}
      {#each data.chats as chat (chat.key)}<Chat {chat} reacted={data.reacted} can />{:else}
        <p class="t-base muted">{m.nobody}</p>
      {/each}
    {:else if tab === "1"}
      <Rows items={data.follows} padding={10}>
        {#snippet row(person)}
          <div class="line">
            <PersonRow person={portrait(person)} name={person.name} role={handle(person.name)} />
            <Button size="small" onclick={() => institutions.do({ watch: "follow", person: person.id, on: false })}>
              {m.unfollow}
            </Button>
          </div>
        {/snippet}
      </Rows>
      {#if !data.follows.length}<p class="t-base muted">{m.nobody}</p>{/if}
    {:else}
      {#each data.posts as post (post.number)}
        <article>
          <p class="t-caption muted">
            {told(institutions.rules?.posts[post.kind])}, {post.event === null
              ? fill(m.waiting, { date: date(post.day) })
              : ago(post.day)}
          </p>
          <p class="t-base">{words(post)}</p>
          {#if post.event === null}
            <div>
              <Button size="small" onclick={() => institutions.do({ watch: "unpost", number: post.number })}>
                {m.cancel}
              </Button>
            </div>
          {:else}
            <p class="t-caption muted numbers">
              {fill(m.replies, { count: f.compact(post.replies) })}, {fill(i18n.m.institutions.media.shares, {
                count: f.compact(post.shares),
              })}, {fill(m.likes, { count: f.compact(post.likes) })}
            </p>
            {#if post.twisted}<Tag text={m.twisted} tone="critical" />{/if}
          {/if}
        </article>
      {:else}<p class="t-base muted">{m.nobody}</p>{/each}
    {/if}
  </section>
  <Panel width={470} label={m.topics}>
    <CardTitle title={fill(m.topics, { place: game.name(data.place) })} />
    <Table
      label={m.topics}
      rows={subjects(data.trends)}
      id={(row) => String(row.event.id)}
      rowHeight={42}
      onopen={(row) => (location.hash = `/news/${row.event.id}`)}
      columns={[
        { key: "topic", label: m.topic, width: 50, text: (row) => tagOf(row.event) },
        { key: "mentions", label: m.mentions, width: 25, align: "right", text: (row) => f.compact(row.mentions) },
        {
          key: "good",
          label: m.good,
          width: 25,
          align: "right",
          text: (row) => fill(m.goodOf, { value: f.percent(row.good) }),
          tone: (row) => (row.good >= 50 ? "positive" : "critical"),
        },
      ]}
    />
    <CardTitle title={m.opinion} />
    <SegmentedBar
      label={m.opinion}
      showLabels
      parts={[
        { value: split[0]!, tone: "positive", label: fill(m.for, { value: f.percent(split[0]!) }) },
        { value: split[1]!, tone: "undecided", label: fill(m.neutral, { value: f.percent(split[1]!) }) },
        { value: split[2]!, tone: "critical", label: fill(m.against, { value: f.percent(split[2]!) }) },
      ]}
    />
    <CardTitle title={m.expected} />
    <Bars
      most={3}
      rows={(expected?.moods ?? []).map((mood, at) => ({
        label: i18n.m.lists.groups[at]!,
        value: mood,
        text: f.signed(mood),
        tone: shade(mood),
      }))}
    />
    <CardTitle title={m.rumour} />
    {#if data.rumours.some((one) => one.state === 0)}<Rumours rumours={data.rumours} can />{:else}
      <p class="t-base muted">{m.noRumour}</p>
    {/if}
    <CardTitle title={m.loud} />
    <Rows items={data.loud} padding={8}>
      {#snippet row(one)}
        <div class="line">
          <a href="#/person/{one.person.id}">
            <PersonRow
              person={portrait(one.person)}
              name={one.person.name}
              role={fill(m.loudLine, { party: partyName(one.party), people: f.compact(one.followers) })}
              state={m.feelings[one.feeling > 14 ? 2 : one.feeling < -10 ? 0 : 1]}
              tone={one.feeling > 14 ? "positive" : one.feeling < -10 ? "critical" : "muted"}
            />
          </a>
          {#if !data!.follows.some((other) => other.id === one.person.id)}
            <Button size="small" onclick={() => institutions.do({ watch: "follow", person: one.person.id, on: true })}>
              {m.follow}
            </Button>
          {/if}
        </div>
      {/snippet}
    </Rows>
  </Panel>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .me,
  .line {
    display: flex;
    align-items: center;
    gap: var(--space-14);
  }

  .line {
    justify-content: space-between;
  }

  .line a {
    flex: 1;
    min-width: 0;
    color: inherit;
    text-decoration: none;
  }

  .box {
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--space-12) var(--space-14);
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
  }

  .feed {
    flex: 1;
    min-width: 0;
    padding: var(--space-18) var(--space-20);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }

  .feed > :global(*) {
    flex: none;
  }

  .live {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: var(--space-16);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--space-16);
  }

  .stage {
    position: relative;
    display: flex;
    justify-content: center;
  }

  .tags {
    position: absolute;
    left: 0;
    top: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .asks {
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    gap: var(--space-8);
  }

  .asks p {
    background: var(--raised);
    border-radius: var(--radius-nav);
    padding: var(--space-8) var(--space-12);
    opacity: 0.6;
  }

  .asks .now {
    opacity: 1;
  }

  article {
    border-top: 1px solid var(--line);
    padding-top: var(--space-12);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-5);
  }
</style>
