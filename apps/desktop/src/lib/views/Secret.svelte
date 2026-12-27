<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PlanetInfo } from "../engine/far.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { decideFar } from "../stores/far.ts";
  import { game } from "../stores/game.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Loading from "../ui/Loading.svelte";
  import Panel from "../ui/Panel.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { likely } from "../world/likely.svelte.ts";
  import { date } from "../world/text.ts";

  /** What nobody will sign: what it does, how likely it is to work, and how likely it is that everybody finds out. */
  const m = $derived(i18n.m.far.secret);
  let data = $state.raw<PlanetInfo | null>(null);
  let target = $state<string>();
  $effect(() => {
    void [game.month, circle.changed];
    void ask("planet", { country: game.subject }).then((found) => (data = found));
  });
  const options = $derived(
    (game.info?.countries ?? [])
      .map((one, id) => ({ value: String(id), label: game.name(one) }))
      .filter((one) => one.value !== String(game.subject))
      .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
  );
  const against = $derived(
    target ?? String(data?.order.find((one) => one.country.id !== game.subject)?.country.id ?? options[0]?.value),
  );
  const going = $derived(data?.going.find((one) => one.state === 0));
  const past = $derived(data?.going.filter((one) => one.state !== 0) ?? []);
  const ends: Tone[] = ["muted", "positive", "muted", "critical"];
</script>

{#if !data}
  <Board><Loading lines={8} /></Board>
{:else}
  {const now = $derived(data)}
  <Board>
    <ScreenTitle title={m.title} sub={m.sub}>
      <Select label={m.against} {options} value={against} onchange={(id) => (target = id)} />
    </ScreenTitle>
    {#if going}
      <Card>
        <CardTitle
          title={`${m.kinds[now.secrets[going.kind]!.id]}: ${game.name(going.target)}`}
          note={fill(m.until, { day: date(going.due) })}
        />
        <Button disabled={!now.head} busy={circle.busy} onclick={() => decideFar({ planet: "stop" })}>{m.stop}</Button>
      </Card>
    {/if}
    <div class="grid">
      {#each now.secrets as one, kind (one.id)}
        <Card>
          <strong class="t-card-title">{m.kinds[one.id]}</strong>
          <span class="t-base muted">{m.texts[one.id]}</span>
          <span class="t-lead">{m.works}: {likely(one.works)}</span>
          <span class="t-lead" style:color={tone(one.found > 30 ? "critical" : "muted")}>
            {m.found}: {likely(one.found)}
          </span>
          <Button
            full
            disabled={!now.head || !!going}
            busy={circle.busy}
            onclick={() => decideFar({ planet: "secret", target: Number(against), kind })}
          >
            {m.go}, {fill(i18n.m.far.strength, { value: one.price })}
          </Button>
        </Card>
      {/each}
    </div>
  </Board>
  <Panel width={420} label={m.past}>
    <CardTitle title={m.past} />
    {#each past as one, id (id)}
      <div class="line">
        <strong class="t-lead">{m.kinds[now.secrets[one.kind]!.id]}</strong>
        <span class="t-base">{game.name(one.target)}, {date(one.due)}</span>
        <span class="t-base" style:color={tone(ends[one.state]!)}>{m.states[one.state]}</span>
      </div>
    {:else}<p class="t-lead muted">{m.nothing}</p>{/each}
  </Panel>
{/if}

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: var(--space-12);
  }

  .line {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  p {
    margin: 0;
  }
</style>
