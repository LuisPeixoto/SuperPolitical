<script lang="ts">
  import { backend } from "../backend.ts";
  import { ask } from "../engine/client.ts";
  import type { AdviceDetails, AdviserInfo } from "../engine/horizon.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import { bodyName, power } from "../stores/power.svelte.ts";
  import type { Settings } from "../stores/settings.svelte.ts";
  import Button from "../ui/Button.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PersonRow from "../ui/PersonRow.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Rows from "../ui/Rows.svelte";
  import Table from "../ui/Table.svelte";
  import TextField from "../ui/TextField.svelte";
  import { toasts } from "../ui/toasts.svelte.ts";
  import { answerText, factText } from "../world/horizon.ts";
  import { markTone } from "../world/power.ts";
  import { date, portrait } from "../world/text.ts";

  /** Ministers who answer with numbers of the game, each one with where to check it (IA-01, IA-02, IA-04). */
  let { settings }: { settings: Settings } = $props();
  const m = $derived(i18n.m.horizon.advisers);
  const f = $derived(format());
  interface Said {
    asked: string;
    answer: AdviceDetails;
    /** Words of a model, once they passed. */
    words: string | null;
  }
  let advisers = $state.raw<AdviserInfo[] | null>(null);
  let questions = $state.raw<{ id: string; body: number }[]>([]);
  let chosen = $state<number | null>(null);
  let talks = $state.raw<Record<number, Said[]>>({});
  let text = $state("");
  let busy = $state(false);
  let end = $state<HTMLElement>();
  $effect(() => {
    void [game.month, power.changed];
    void ask("advisers", {})
      .then((found) => ([advisers, questions] = [found.advisers, found.questions]))
      .catch(() => (advisers = []));
  });
  const one = $derived(advisers?.find((other) => other.body === chosen) ?? advisers?.[0] ?? null);
  const talk = $derived(one ? (talks[one.body] ?? []) : []);
  const own = $derived(questions.filter((question) => question.body === one?.body));
  const factsOf = (answer: AdviceDetails) =>
    answer.facts.map((fact) => `${m.facts[fact.key] ?? fact.key}: ${factText(fact, answer.coin ?? "USD")}`);
  async function send(question: string | undefined, asked: string) {
    if (!one || !asked.trim()) return;
    const { body } = one;
    busy = true;
    try {
      const answer = await ask("advise", question ? { body, question } : { body, text: asked });
      const said: Said = { asked, answer, words: null };
      talks = { ...talks, [body]: [...(talks[body] ?? []), said] };
      text = "";
      const { writer, writerAddress: address, writerModel: model } = settings.choices;
      if (writer === "local" && answer.facts.length) {
        // The model only says the same in other words. What does not pass is thrown away, and the text of the game stays.
        const language = i18n.m.settings.languages[i18n.language];
        const words = answerText(answer.answer, answer.facts, answer.coin ?? "USD");
        const facts = factsOf(answer);
        const other = await backend.rewrite({ address, model, words, facts, language }).catch(() => null);
        if (other) {
          talks = {
            ...talks,
            [body]: talks[body]!.map((line) => (line === said ? { ...line, words: other } : line)),
          };
        } else toasts.show(m.aiFailed);
      }
    } finally {
      busy = false;
      end?.scrollIntoView({ block: "end" });
    }
  }
  const verdict = (right: boolean | null): 0 | 1 | 2 => (right === null ? 2 : right ? 1 : 0);
  const verdicts = ["critical", "positive", "muted"] as const;
</script>

{#if !advisers}
  <div class="alone"><Loading lines={8} /></div>
{:else if !one}
  <div class="alone"><EmptyState main title={m.none} text={m.noneText} icon="government" /></div>
{:else}
  <Panel width={380} label={m.title}>
    <CardTitle title={m.title} main />
    <ul>
      {#each advisers as other (other.body)}
        <li>
          <button type="button" aria-pressed={other === one} onclick={() => (chosen = other.body)}>
            <PersonRow
              person={portrait(other.person)}
              name={other.person.name}
              role={bodyName(other.body)}
              state={other.right === null ? undefined : f.percent(other.right)}
              tone={markTone(other.right ?? other.expected)}
            />
          </button>
        </li>
      {/each}
    </ul>
    <p class="t-detail muted">{m.limits}</p>
  </Panel>
  <section class="talk" aria-label={one.person.name}>
    <header>
      <Portrait person={portrait(one.person)} name={one.person.name} size={64} silent />
      <div>
        <h2 class="t-title-side">{one.person.name}</h2>
        <p class="t-base muted">
          {one.right === null
            ? fill(m.expected, { body: bodyName(one.body), value: f.percent(one.expected) })
            : fill(m.right, { body: bodyName(one.body), value: f.percent(one.right) })}
        </p>
      </div>
    </header>
    <div class="lines" role="log">
      <p class="bubble t-base">{m.hello}</p>
      {#each talk as said, at (at)}
        {const { answer } = $derived(said)}
        <p class="bubble mine t-base">{said.asked}</p>
        {#if answer.person && answer.body !== one.body}
          <p class="t-detail muted">
            {fill(m.redirect, { name: answer.person.name, body: bodyName(answer.body) })}
          </p>
        {/if}
        <p class="bubble t-base">
          {said.words ?? answerText(answer.answer, answer.facts, answer.coin ?? "USD")}
        </p>
        {#if answer.facts.length}
          <div class="facts">
            <CardTitle title={m.used} small note={m.usedNote} />
            <Table
              label={m.used}
              rows={answer.facts}
              id={(row) => row.key}
              rowHeight={36}
              onopen={(row) => (location.hash = row.route)}
              columns={[
                { key: "data", label: m.data, width: 40, text: (row) => m.facts[row.key] ?? row.key },
                {
                  key: "value",
                  label: m.value,
                  width: 26,
                  align: "right",
                  text: (row) => factText(row, answer.coin ?? "USD"),
                },
                {
                  key: "from",
                  label: m.from,
                  width: 34,
                  align: "right",
                  text: (row) => m.sources[row.source] ?? row.source,
                },
              ]}
            />
          </div>
          <span class="chips">
            {#if answer.topic !== null && answer.topic !== undefined}
              <Button
                size="small"
                busy={horizon.busy}
                onclick={() => horizon.future(answer.body, answer.topic!, m.foreseen)}
              >
                {m.future}
              </Button>
            {/if}
            <Button size="small" href="#/forecasts">{m.test}</Button>
          </span>
        {/if}
      {/each}
      <span bind:this={end}></span>
    </div>
    <span class="chips">
      {#each own as question (question.id)}
        <Button size="small" disabled={busy} onclick={() => send(question.id, m.questions[question.id] ?? "")}>
          {m.questions[question.id]}
        </Button>
      {/each}
    </span>
    <form
      onsubmit={(event) => {
        event.preventDefault();
        void send(undefined, text);
      }}
    >
      <TextField label={m.placeholder} bind:value={text} maxlength={200} />
      <Button variant="primary" size="large" {busy} disabled={!text.trim()} onclick={() => send(undefined, text)}>
        {m.ask}
      </Button>
    </form>
  </section>
  <Panel width={420} label={m.thinks}>
    <CardTitle title={m.thinks} />
    <Meter label={m.agrees} value={one.agrees} text={f.percent(one.agrees)} tone={markTone(one.agrees)} />
    <Meter label={m.loyalty} value={one.loyalty} tone={markTone(one.loyalty)} />
    <Meter label={m.skill} value={one.skill} tone={markTone(one.skill)} />
    <CardTitle title={m.wants} />
    <div>
      <Rows items={one.goals} padding={10} tall>
        {#snippet row(goal)}<ItemRow title={i18n.m.traits.goals[goal] ?? ""} />{/snippet}
      </Rows>
    </div>
    <CardTitle title={m.before} />
    <div>
      <Rows items={one.told} padding={10} tall>
        {#snippet row(told)}
          <ItemRow
            title={fill(m.said, { topic: m.topics[told.topic]!, value: f.percent(told.said, 1) })}
            text={told.real === null
              ? fill(m.due, { date: date(told.due) })
              : fill(m.real, { value: f.percent(told.real, 1) })}
            tag={m.verdicts[verdict(told.right)]}
            tone={verdicts[verdict(told.right)]}
          />
        {/snippet}
      </Rows>
    </div>
    {#if !one.told.length}<p class="t-base muted">{m.noBefore}</p>{/if}
    <div class="ai">
      {const words = $derived(settings.choices.writer === "local" ? m.aiOn : m.ai)}
      <ItemRow title={words[0]!} text={words[1]} icon="settings">
        <Button size="small" href="#/settings">{m.settings}</Button>
      </ItemRow>
    </div>
  </Panel>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  li button {
    width: 100%;
    padding: var(--space-10) var(--space-12);
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
    background: none;
    color: inherit;
    text-align: left;
  }

  li button:hover,
  li button[aria-pressed="true"] {
    background: var(--raised);
  }

  .talk {
    flex: 1;
    min-width: 0;
    padding: var(--space-18) var(--space-20);
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-14);
    border-bottom: 1px solid var(--line);
    padding-bottom: var(--space-14);
  }

  .lines {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-12);
  }

  .lines > :global(*) {
    flex: none;
  }

  .bubble {
    max-width: 82%;
    padding: var(--space-10) var(--space-14);
    border-radius: var(--radius-card);
    background: var(--raised);
  }

  .mine {
    align-self: flex-end;
    background: var(--you);
    color: var(--bg);
  }

  .facts {
    width: min(100%, 640px);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--space-12) var(--space-14);
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  form {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: end;
    gap: var(--space-10);
  }

  .ai {
    margin-top: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
    padding: var(--space-12) var(--space-14);
  }

  @media (max-width: 1500px) {
    .bubble {
      max-width: 94%;
    }
  }
</style>
