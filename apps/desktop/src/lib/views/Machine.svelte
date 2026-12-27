<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { SupplyInfo } from "../engine/supply.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { provide } from "../stores/supply.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import CountryPicker from "../world/CountryPicker.svelte";

  /** What the law says and what arrives, the people who make it move, what escapes them, and what the country chose to be good at. */
  const m = $derived(i18n.m.supply);
  const w = $derived(m.machine);
  const f = $derived(format());
  let data = $state.raw<SupplyInfo | null>(null);
  $effect(() => {
    void [game.month, circle.changed];
    void ask("supply", { country: game.subject }).then((found) => (data = found));
  });
  const good = (value: number): Tone => (value > 62 ? "positive" : value > 38 ? "warning" : "critical");
</script>

{#snippet act(title: string, text: string, cost: number, off: boolean, run: () => void)}
  <Card>
    <CardTitle {title} small />
    <p class="t-base">{text}</p>
    <div class="end">
      <Button full disabled={off} busy={circle.busy} onclick={run}>{fill(m.strength, { value: cost })}</Button>
    </div>
  </Card>
{/snippet}

<Board>
  <ScreenTitle title={w.title} sub={w.sub}><CountryPicker /></ScreenTitle>
  {#if data}
    {const now = $derived(data)}
    <Card>
      <div class="law">
        <strong class="t-display-large" style:color={tone(good(now.capacity))}>{f.percent(now.capacity)}</strong>
        <span class="t-panel-title">{w.arrives}</span>
      </div>
      <div class="meters">
        <Meter label={w.meters[0]!} value={now.morale} text={f.percent(now.morale)} tone={good(now.morale)} />
        <Meter label={w.meters[1]!} value={now.fear} text={f.percent(now.fear)} tone={good(100 - now.fear)} />
        <Meter
          label={w.meters[2]!}
          value={now.evasion}
          text={f.percent(now.evasion)}
          tone={good(100 - now.evasion * 1.4)}
        />
        <Meter
          label={w.meters[3]!}
          value={now.informal}
          text={f.percent(now.informal)}
          tone={good(100 - now.informal * 1.3)}
        />
        <Meter label={w.meters[4]!} value={now.shadow} text={f.percent(now.shadow)} tone={good(100 - now.shadow * 2)} />
      </div>
    </Card>
    <h2 class="t-card-title">{w.staff}</h2>
    <div class="five">
      {#each w.acts as title, how (how)}
        {@render act(
          title,
          w.texts[how]!,
          w.costs[how]!,
          !now.governs,
          () => void provide({ supply: "staff", how }, m.done),
        )}
      {/each}
      {@render act(w.inspect, w.inspectText, 6, !now.governs, () => void provide({ supply: "inspect" }, m.done))}
    </div>
    <h2 class="t-card-title">{w.shadow}</h2>
    <div class="five">
      {#each w.shadowActs as title, how (how)}
        {@render act(
          title,
          w.shadowTexts[how]!,
          w.shadowCosts[how]!,
          !now.governs,
          () => void provide({ supply: "shadow", how }, m.done),
        )}
      {/each}
    </div>
    <Card>
      <CardTitle title={m.bet.title} note={m.bet.sub} />
      {#if now.bet}
        <p class="t-lead">
          {m.bet.now}: <strong style:color={tone("you")}>{m.bet.areas[now.bet.area]}</strong>, {f.plural(
            m.bet.since,
            now.bet.months,
          )}.
          {now.bet.months > 60 ? m.bet.late : m.bet.early}
        </p>
      {:else}<p class="t-lead">{m.bet.none}</p>{/if}
      <div class="five">
        {#each m.bet.areas as title, area (area)}
          <button
            type="button"
            class={{ on: now.bet?.area === area }}
            disabled={!now.nation || circle.busy || now.bet?.area === area}
            onclick={() => provide({ supply: "bet", area }, m.done)}
          >
            <strong class="t-card-title-small">{title}</strong><span class="t-base">{m.bet.texts[area]}</span>
          </button>
        {/each}
      </div>
    </Card>
  {:else}<Loading lines={8} />{/if}
</Board>

<style>
  .law {
    display: flex;
    align-items: baseline;
    gap: var(--space-20);
  }

  .law span {
    font-weight: 400;
  }

  .meters {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: var(--space-20);
  }

  .five {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
    gap: var(--space-12);
  }

  .end {
    margin-top: auto;
  }

  p,
  h2 {
    margin: 0;
  }

  p {
    color: var(--body);
    font-weight: 400;
  }

  .five > button {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    padding: var(--space-14) var(--space-16);
    text-align: left;
    color: var(--ink);
    background: var(--bg);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-card);
  }

  .five > button:hover:not(:disabled) {
    border-color: var(--ink);
  }

  .five > .on {
    border: 2px solid var(--you);
  }

  .five > button span {
    color: var(--body);
  }
</style>
