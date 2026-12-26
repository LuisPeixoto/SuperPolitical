<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { MovementInfo, MovementsDetails } from "../engine/elections.ts";
  import { follow } from "../engine/follow.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { lawName, power } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import CauseChain from "../ui/CauseChain.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Icon from "../ui/Icon.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import Select from "../ui/Select.svelte";
  import Slider from "../ui/Slider.svelte";
  import Tag from "../ui/Tag.svelte";
  import TextField from "../ui/TextField.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import Bars from "../world/Bars.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import { people } from "../world/text.ts";
  import { told } from "../world/votes.ts";

  /** People who organize for something, and what the player can do with them, with an office or without one (PER-11, SOC-05). */
  const m = $derived(i18n.m.votes.movements);
  const f = $derived(format());
  let data = $state.raw<MovementsDetails | null>(null);
  const followAll = follow<MovementsDetails>((found) => (data = found));
  $effect(() => {
    void [game.month, power.changed];
    const country = game.subject;
    followAll(String(country), () => ask("movements", { country }));
  });
  let creating = $state(false);
  let name = $state("");
  let cause = $state("1");
  let which = $state<string | null>(null);
  let region = $state<string | null>(null);
  let money = $state(0);
  const causeOf = (number: number) => race.rules?.causes.find((one) => one.number === number);
  const nameOf = (one: MovementInfo) => one.name || told(causeOf(one.cause));
  const noteOf = (number: number) => {
    const found = causeOf(number);
    return found ? (i18n.language === "pt-BR" ? found.notePt : found.noteEn) : "";
  };
  const stageTone: Tone[] = ["positive", "warning", "warning", "critical"];
  /** What makes sense today: who governs receives or answers, and the others speak, give or lead. */
  const acts = (one: MovementInfo, governs: boolean) =>
    governs ? [4, 1, 5] : [0, 1, one.led ? 2 : one.bond >= 62 && (one.close ?? 0) >= 38 ? 3 : 2];
</script>

{#if !data}
  <div class="alone"><Loading lines={8} /></div>
{:else}
  {const rally = $derived(
    data.movements.find((one) => String(one.number) === which) ??
      data.movements.find((one) => one.led) ??
      data.movements[0],
  )}
  {const crowd = $derived(data.crowds.find((one) => String(one.region) === region) ?? data.crowds[0])}
  {const savings = $derived(race.career?.savings ?? 0)}
  <Board>
    <ScreenTitle title={m.title} sub={m.sub}>
      <CountryPicker />
      {#if data.mine}<Button variant="primary" onclick={() => (creating = true)}>{m.create}</Button>{/if}
    </ScreenTitle>
    {#if data.movements.length}
      <div class="three">
        {#each data.movements as one (one.number)}
          {const color = $derived(stageTone[one.stage] ?? "positive")}
          <Card>
            <header>
              <span class="ring" style:color={tone(color)}>
                <Icon name={causeOf(one.cause)?.icon ?? "society"} size={22} />
              </span>
              <div>
                <strong class="t-card-title">{nameOf(one)}</strong>
                <p class="t-caption muted">{fill(m.people, { value: people(one.people) })}</p>
              </div>
              <Tag text={one.led ? m.yours : m.stages[one.stage]!} tone={one.led ? "you" : color} />
            </header>
            <p class="t-base body">{noteOf(one.cause)}</p>
            <Meter label={m.force} value={one.strength} text={f.number(one.strength)} tone={color} />
            {#if data.mine}
              <Meter label={m.bond} value={one.bond} text={f.number(one.bond)} tone="you" />
              <div class="acts">
                {#each acts(one, data.governs) as how (how)}
                  <Button
                    size="small"
                    full
                    busy={race.busy}
                    onclick={() => race.step({ do: "movement", number: one.number, how }, m.done[how])}
                  >
                    {m.acts[how]}
                  </Button>
                {/each}
              </div>
            {/if}
          </Card>
        {/each}
      </div>
    {:else}<Card><EmptyState title={m.none} text={m.noneText} icon="society" /></Card>{/if}
    <div class="pair">
      <Card>
        <CardTitle title={m.grows} />
        <CauseChain
          label={m.grows}
          causes={m.steps.map((text, at) => ({
            text,
            icon: (["economy", "society", "alert", "works", "news"] as const)[at]!,
            tone: (["warning", "warning", "critical", "party-1", "party-2"] as const)[at]!,
          }))}
        />
        <CardTitle title={m.causes} small />
        <Bars
          most={100}
          tone="warning"
          rows={[...data.causes]
            .sort((a, b) => b.reason - a.reason)
            .slice(0, 5)
            .map((one) => ({ label: told(causeOf(one.number)), value: one.reason, text: f.number(one.reason) }))}
        />
        {#if rally}<KeyValues
            rows={[
              {
                label: `${m.answer}: ${nameOf(rally)}`,
                value: lawName(power.rules?.laws.find((law) => law.id === causeOf(rally.cause)?.law)?.number ?? null),
              },
            ]}
          />{/if}
      </Card>
      {#if data.mine && rally && crowd}
        <Card>
          <CardTitle title={m.rally} />
          <Select
            label={m.which}
            options={data.movements.map((one) => ({ value: String(one.number), label: nameOf(one) }))}
            value={String(rally.number)}
            onchange={(value) => (which = value)}
          />
          <Select
            label={m.place}
            options={data.crowds.map((one) => ({ value: String(one.region), label: game.name(one.place) }))}
            value={String(crowd.region)}
            onchange={(value) => (region = value)}
          />
          <Slider
            label={m.money}
            value={Math.min(money, savings)}
            max={Math.max(1, Math.round(savings))}
            step={Math.max(1, Math.round(savings / 50))}
            text={f.compact(Math.min(money, savings))}
            oninput={(value) => (money = value)}
          />
          {const drawn = $derived(
            crowd.none + (crowd.all - crowd.none) * Math.sqrt(savings ? Math.min(1, money / savings) : 0),
          )}
          <p class="t-detail muted">{fill(m.expected, { from: people(drawn * 0.7), to: people(drawn * 1.3) })}</p>
          <Button
            variant="primary"
            busy={race.busy}
            onclick={() =>
              race.step(
                {
                  do: "rally",
                  number: rally.number,
                  region: crowd.region,
                  money: Math.min(
                    race.career?.savingsCents ?? 0,
                    Math.round(money / Math.max(race.career?.each ?? 1, 1e-9)),
                  ),
                },
                m.called,
              )}
          >
            {m.call}
          </Button>
        </Card>
      {/if}
    </div>
  </Board>
  <Dialog open={creating} title={m.create} onclose={() => (creating = false)}>
    <TextField label={m.name} bind:value={name} maxlength={40} />
    <Select
      label={m.cause}
      options={data.causes
        .filter((one) => !one.taken)
        .map((one) => ({ value: String(one.number), label: told(causeOf(one.number)) }))}
      value={cause}
      onchange={(value) => (cause = value)}
    />
    <p class="t-detail muted">
      {noteOf(Number(cause))}
      {fill(m.reason, { value: data.causes.find((one) => String(one.number) === cause)?.reason ?? 0 })}
      {m.createText}
    </p>
    {#snippet actions()}
      <Button onclick={() => (creating = false)}>{i18n.m.ministries.keep}</Button>
      <Button
        variant="primary"
        disabled={!name.trim()}
        onclick={async () => {
          if (await race.step({ do: "create", cause: Number(cause), name }, m.created)) creating = false;
        }}
      >
        {m.create}
      </Button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--gap-cards);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(380px, 1fr));
    gap: var(--gap-cards);
  }

  header {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: var(--space-12);
  }

  .ring {
    width: 48px;
    height: 48px;
    border: 2px solid;
    border-radius: var(--radius-pill);
    display: grid;
    place-items: center;
  }

  .acts {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: var(--space-8);
  }
</style>
