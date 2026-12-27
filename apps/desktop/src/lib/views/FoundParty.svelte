<script lang="ts">
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ChipSet from "../ui/ChipSet.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Icon from "../ui/Icon.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Slider from "../ui/Slider.svelte";
  import Swatches from "../ui/Swatches.svelte";
  import TextField from "../ui/TextField.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { belief, people } from "../world/text.ts";
  import { told } from "../world/votes.ts";

  /** A new party: what it is called, what it stands for and the signatures it needs (ELE-02). */
  const m = $derived(i18n.m.votes.found);
  const f = $derived(format());
  const me = $derived(race.career);
  const colors: Tone[] = ["you", "positive", "warning", "party-1", "party-2", "critical"];
  const symbols = [
    "politics",
    "society",
    "environment",
    "energy",
    "justice",
    "education",
    "world",
    "works",
    "health",
    "infrastructure",
    "trade",
    "defense",
  ];
  let [name, short, motto] = $state(["", "", ""]);
  let [symbol, color, economy, customs] = $state([0, 0, 45, 45]);
  let flags = $state<string[]>([]);
  let monthly = $state(0);
  const one = $derived(me?.founding ?? me?.founded ?? null);
  const shown = $derived(one ?? { name, short, motto, symbol, color, economy, customs, flags: flags.map(Number) });
  const ready = $derived(name.trim() !== "" && short.trim() !== "" && (me?.savings ?? 0) >= (me?.partyNeeds.cost ?? 0));
  /** The engine counts in cents of its own; the slider is in the money of the country. */
  const cents = (value: number) => Math.round(value / Math.max(me?.each ?? 1, 1e-9));
  const most = $derived(Math.max(1, Math.round((me?.savings ?? 0) / 6)));
  const months = $derived.by(() => {
    if (!me?.founding || me.founding.signed === 0) return null;
    const lived = Math.max(1, ((game.day ?? 0) - me.founding.since) / 30);
    return Math.ceil((me.founding.needed - me.founding.signed) / (me.founding.signed / lived));
  });
</script>

{#if !race.known}
  <div class="alone"><Loading lines={8} /></div>
{:else if !me}
  <div class="alone"><EmptyState main title={m.title} text={i18n.m.power.refusals.noOffice} icon="politics" /></div>
{:else}
  <Board>
    <ScreenTitle
      title={me.founded ? m.done : m.title}
      sub={me.founded ? m.doneText : fill(m.law, { count: people(me.partyNeeds.signatures) })}
    >
      {#if me.founding}
        <Button variant="danger" onclick={() => race.step({ do: "street", monthly: -1 })}>{m.giveUp}</Button>
      {:else if !me.founded}
        <Button
          variant="primary"
          disabled={!ready}
          busy={race.busy}
          onclick={() =>
            race.step(
              {
                do: "found",
                name,
                short,
                motto,
                symbol,
                color,
                economy,
                customs,
                flags: flags.map(Number),
                monthly: cents(monthly),
              },
              m.registered,
            )}
        >
          {m.register}
        </Button>
      {/if}
      <Button href="#/parties">{i18n.m.parties.title}</Button>
    </ScreenTitle>
    <div class="three">
      <Card>
        <div class="flag" style:background={tone(colors[shown.color] ?? "you")}>
          <span class="ring"><Icon name={symbols[shown.symbol] ?? "politics"} size={56} /></span>
          <strong class="t-display">{shown.name || m.example}</strong>
          <span class="t-lead">{shown.short.toUpperCase()}</span>
          <span class="t-lead">{shown.motto}</span>
        </div>
        {#if !one}
          <TextField label={m.name} bind:value={name} maxlength={40} />
          <TextField label={m.short} bind:value={short} maxlength={6} />
          <TextField label={m.motto} bind:value={motto} maxlength={60} />
          <span class="t-base muted">{m.symbol}</span>
          <div class="symbols" role="radiogroup" aria-label={m.symbol}>
            {#each symbols as id, at (id)}
              <button
                type="button"
                role="radio"
                aria-checked={symbol === at}
                aria-label={`${m.symbol} ${at + 1}`}
                onclick={() => (symbol = at)}
              >
                <Icon name={id} size={22} />
              </button>
            {/each}
          </div>
          <Swatches
            label={m.color}
            option={i18n.m.character.option}
            colors={colors.map((id) => tone(id))}
            value={color}
            onchange={(at) => (color = at)}
          />
        {/if}
        <KeyValues
          rows={[
            {
              label: m.cost,
              value: f.compact(me.partyNeeds.cost),
              tone: me.savings >= me.partyNeeds.cost ? "ink" : "critical",
            },
            { label: m.savings, value: f.compact(me.savings) },
          ]}
        />
      </Card>
      <Card>
        <CardTitle title={m.stands} />
        <Slider
          label={m.economy}
          value={shown.economy}
          text={belief(0, shown.economy)}
          disabled={one !== null}
          oninput={(value) => (economy = value)}
        />
        <Slider
          label={m.customs}
          value={shown.customs}
          text={belief(1, shown.customs)}
          disabled={one !== null}
          oninput={(value) => (customs = value)}
        />
        <span class="t-base muted">{m.flags}</span>
        <ChipSet
          label={m.flags}
          options={(race.rules?.promises ?? []).map((promise, at) => ({ value: String(at), label: told(promise) }))}
          values={shown.flags.map(String)}
          onchange={(values) => {
            if (!one && values.length <= 3) flags = values;
          }}
        />
      </Card>
      <div class="stack">
        <Card>
          <CardTitle title={m.signatures} />
          <Meter
            label={fill(m.of, {
              signed: people(one?.signed ?? 0),
              needed: people(one?.needed ?? me.partyNeeds.signatures),
            })}
            value={((one?.signed ?? 0) * 100) / Math.max(1, one?.needed ?? 1)}
            text={f.percent(((one?.signed ?? 0) * 100) / Math.max(1, one?.needed ?? 1))}
            tone="you"
          />
          {#if months !== null}<p class="t-detail muted">{fill(m.pace, { count: f.number(months) })}</p>{/if}
          {#if !me.founded}
            <Slider
              label={m.street}
              value={me.founding && monthly === 0 ? Math.min(most, Math.round(me.founding.monthly)) : monthly}
              max={most}
              step={Math.max(1, Math.round(most / 40))}
              text={f.compact(me.founding && monthly === 0 ? me.founding.monthly : monthly)}
              oninput={(value) => (monthly = value)}
            />
            {#if me.founding && monthly > 0}
              <Button variant="soft" onclick={() => race.step({ do: "street", monthly: cents(monthly) })}>
                {i18n.m.votes.campaign.apply}
              </Button>
            {/if}
          {/if}
        </Card>
        <Card>
          <CardTitle title={m.changes} />
          <KeyValues
            rows={[
              { label: m.leads, value: m.yours, tone: "you" },
              { label: m.seats, value: m.few },
            ]}
          />
        </Card>
      </div>
    </div>
  </Board>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(330px, 1fr));
    gap: var(--gap-cards);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
  }

  .flag {
    border-radius: var(--radius-card);
    padding: var(--space-26);
    color: var(--bg);
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    overflow-wrap: anywhere;
  }

  .flag .ring {
    width: 110px;
    height: 110px;
    border: 4px solid;
    border-radius: var(--radius-card);
    display: grid;
    place-items: center;
  }

  .symbols {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }

  .symbols button {
    width: 44px;
    height: 44px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
    background: none;
    display: grid;
    place-items: center;
  }

  .symbols button[aria-checked="true"] {
    border: 3px solid var(--you);
  }
</style>
