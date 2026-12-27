<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { StoryAnswers } from "../engine/story.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Bar from "../ui/Bar.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ChipSet from "../ui/ChipSet.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import Face from "../world/circle/Face.svelte";
  import { likely } from "../world/likely.svelte.ts";
  import { date } from "../world/text.ts";

  /** What the others are after, as far as it reached the player, and what the player is after with some of them. */
  const g = $derived(i18n.m.circle);
  const m = $derived(g.plots);
  let data = $state.raw<StoryAnswers["plots"]>(null);
  let open = $state(false);
  let target = $state("");
  let through = $state("0");
  let partners = $state<string[]>([]);
  $effect(() => {
    circle.follow();
    void ask("plots", {}).then((found) => {
      data = found;
      if (!target) target = String(found?.people.find((one) => one.bond.key === "rival")?.bond.person.id ?? "");
    });
  });
  const clueTones: Tone[] = ["muted", "warning", "you", "critical"];
  const helps = $derived(
    (data?.people ?? [])
      .filter((one) => String(one.bond.person.id) !== target)
      .map((one) => ({ bond: one.bond, help: one.help.find(([id]) => String(id) === target)?.[1] ?? 0 }))
      .filter((one) => one.help >= 22)
      .sort((a, b) => b.help - a.help)
      .slice(0, 10),
  );
  const helpWord = (help: number) => m.helps[help < 38 ? 0 : help < 62 ? 1 : 2]!;
  const helpTone = (help: number): Tone => (help < 38 ? "critical" : help < 62 ? "warning" : "positive");
  const learned = $derived((data?.habits ?? []).map((times, at) => ({ times, at })).filter((one) => one.times >= 5));
  async function begin() {
    const done = await circle.do(
      { tale: "plot", target: Number(target), through: Number(through), with: partners.map(Number) },
      m.began,
    );
    if (done) [open, partners] = [false, []];
  }
</script>

<Board>
  <ScreenTitle title={m.title}>
    {#if !data?.plot}<Button variant="primary" onclick={() => (open = true)}>{m.start}</Button>{/if}
  </ScreenTitle>
  {#if data?.plot}
    {const plot = $derived(data.plot)}
    <Card>
      <CardTitle title={m.mine} note={m.ways[plot.through]} />
      <div class="table">
        <div class="target">
          {#if plot.target}
            <Face bond={plot.target} size={92} note={fill(m.heard[plot.heard]!, { name: plot.target.person.name })} />
          {/if}
          <span class="t-base muted">{m.ready}</span>
          <Bar value={plot.ready / 10} tone="you" />
          <span class="t-base muted">{m.odds}</span>
          <strong class="t-title-side">{likely(plot.odds)}</strong>
        </div>
        <ul>
          {#each plot.partners as one, k (k)}
            <li>
              {#if one.who}<Face bond={one.who} size={64} note={helpWord(one.help)} />{/if}
              <span class="dot" style:background={tone(helpTone(one.help))}></span>
            </li>
          {/each}
          {#each { length: Math.max(0, 4 - plot.partners.length) } as _, k (k)}<li class="empty t-base">
              {m.seat}
            </li>{/each}
        </ul>
      </div>
      <div class="acts">
        <Button
          variant="primary"
          size="large"
          busy={circle.busy}
          disabled={plot.ready < 334}
          onclick={() => circle.do({ tale: "strike", stop: false })}
        >
          {m.strike}
        </Button>
        <Button size="large" busy={circle.busy} onclick={() => circle.do({ tale: "strike", stop: true })}>
          {m.stop}
        </Button>
      </div>
    </Card>
  {/if}
  <div class="two">
    <Card>
      <CardTitle title={m.plans} />
      {#each data?.plans ?? [] as plan, k (k)}
        <div class="plan">
          {#if plan.who}<Face bond={plan.who} note={plan.aim === null ? m.unknown : m.aims[plan.aim]} />{/if}
          <span class="t-detail muted">{date(plan.since)}</span>
          <Tag
            text={plan.state ? m.ended[plan.state]! : m.clues[plan.clue]!}
            tone={plan.state === 2 ? "positive" : plan.state === 1 ? "critical" : clueTones[plan.clue]}
          />
          {#if plan.state === 0 && plan.who}
            <Button
              size="small"
              busy={circle.busy}
              title={g.web.confrontText}
              onclick={() => circle.do({ tale: "confront", person: plan.who!.person.id })}
            >
              {g.web.confront}
            </Button>
          {/if}
        </div>
      {:else}<EmptyState title={m.quiet} text={m.quietText} icon="search" />{/each}
    </Card>
    <Card>
      <CardTitle title={m.habits} />
      {#each learned as one (one.at)}<p class="t-lead">{m.habitWords[one.at]}</p>{:else}<p class="t-base muted">
          {m.noHabits}
        </p>{/each}
      {#if data?.past.length}
        <CardTitle title={m.past} small />
        {#each data.past as one, k (k)}
          <div class="past t-base">
            <span>{one.target?.person.name}</span><span class="muted">{date(one.since)}</span><span
              style:color={tone(one.state === 1 ? "positive" : one.state === 2 ? "critical" : "muted")}
            >
              {m.states[one.state]}
            </span>
          </div>
        {/each}
      {/if}
    </Card>
  </div>
</Board>

<Dialog {open} title={m.start} onclose={() => (open = false)}>
  <div class="form">
    <Select
      label={m.target}
      options={(data?.people ?? []).map((one) => ({ value: String(one.bond.person.id), label: one.bond.person.name }))}
      value={target}
      onchange={(value) => ([target, partners] = [value, []])}
    />
    <Select
      label={m.through}
      options={m.ways.map((label, at) => ({ value: String(at), label }))}
      value={through}
      onchange={(value) => (through = value)}
    />
    <span class="t-lead">{m.with}</span>
    <span class="t-detail muted">{m.withText}</span>
    <ChipSet
      label={m.with}
      options={helps.map((one) => ({
        value: String(one.bond.person.id),
        label: `${one.bond.person.name}: ${helpWord(one.help)}`,
      }))}
      values={partners}
      onchange={(value) => (partners = value.slice(-4))}
    />
  </div>
  {#snippet actions()}
    <Button variant="primary" busy={circle.busy} disabled={!partners.length || !target} onclick={begin}>
      {m.begin}
    </Button>
  {/snippet}
</Dialog>

<style>
  .two {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1.7fr) minmax(300px, 1fr);
    gap: var(--gap-cards);
  }

  .table {
    display: grid;
    grid-template-columns: minmax(280px, 1fr) 2fr;
    gap: var(--space-26);
  }

  .target {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: var(--space-12);
  }

  li {
    position: relative;
    display: flex;
    align-items: center;
    min-height: 92px;
    padding: var(--space-12) var(--space-16);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  .empty {
    justify-content: center;
    color: var(--muted);
    border-style: dashed;
  }

  .dot {
    position: absolute;
    right: var(--space-14);
    top: var(--space-14);
    width: 12px;
    height: 12px;
    border-radius: var(--radius-pill);
  }

  .acts {
    display: flex;
    gap: var(--space-10);
  }

  .plan {
    display: grid;
    grid-template-columns: 1fr auto auto auto;
    align-items: center;
    gap: var(--space-14);
    padding: var(--space-12) 0;
    border-top: 1px solid var(--line);
  }

  .past {
    display: grid;
    grid-template-columns: 1fr auto auto;
    gap: var(--space-12);
    padding: var(--space-8) 0;
    border-top: 1px solid var(--line);
  }

  p {
    margin: 0;
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-14);
  }
</style>
