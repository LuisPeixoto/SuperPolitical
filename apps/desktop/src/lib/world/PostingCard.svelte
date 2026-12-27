<script lang="ts">
  import { likely } from "./likely.svelte.ts";
  import { ask } from "../engine/client.ts";
  import type { PostingDetails } from "../engine/horizon.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import ItemRow from "../ui/ItemRow.svelte";
  import Meter from "../ui/Meter.svelte";
  import Select from "../ui/Select.svelte";
  import { levelTone } from "./affairs.ts";
  import { told } from "./horizon.ts";
  import { date } from "./text.ts";

  /** The post of a diplomat: where it is, what can be done there, and what it changed (MOD-04). Nobody else sees it. */
  const m = $derived(i18n.m.horizon.posting);
  const f = $derived(format());
  let data = $state.raw<PostingDetails | null>(null);
  let wanted = $state("");
  $effect(() => {
    void [game.month, power.changed];
    void ask("posting", {})
      .then((found) => (data = found))
      .catch(() => (data = null));
  });
  const countries = $derived(
    (game.info?.countries ?? [])
      .map((one, id) => ({ value: String(id), label: game.name(one) }))
      .filter((one) => Number(one.value) !== game.home)
      .sort((a, b) => a.label.localeCompare(b.label, i18n.language)),
  );
  const post = $derived(data?.posting ?? null);
</script>

{#if data?.diplomat}
  <Card>
    <CardTitle title={m.title} />
    <div class="parts">
      <div>
        {#if post}
          <p class="t-row">{fill(m.host, { place: game.name(post.host) })}</p>
          <Meter label={m.trust} value={post.trust} text={f.percent(post.trust)} tone={levelTone(post.trust)} />
          <p class="t-detail muted">
            {m.done}: {fill(m.doneOf, { good: f.number(post.done[0]), bad: f.number(post.done[1]) })}
          </p>
          {#if post.mission}
            <p class="t-base body">
              {fill(m.going, {
                name: told(horizon.rules?.markets.missions[post.mission.kind]).toLocaleLowerCase(i18n.language),
                date: date(post.mission.due),
              })}
            </p>
          {/if}
        {/if}
        <div class="move">
          <Select
            label={m.move}
            hideLabel
            options={countries}
            value={wanted || String(post?.host.id ?? countries[0]?.value ?? "")}
            onchange={(value) => (wanted = value)}
          />
          <Button
            size="small"
            disabled={!wanted || Number(wanted) === post?.host.id}
            busy={horizon.busy}
            onclick={() => horizon.venture({ venture: "post", country: Number(wanted) }, m.moved)}
          >
            {m.move}
          </Button>
        </div>
      </div>
      {#if post && !post.mission}
        <div>
          <CardTitle title={m.missions} small />
          {#each horizon.rules?.markets.missions ?? [] as mission, kind (mission.id)}
            <ItemRow
              title={told(mission)}
              text={fill(m.text, {
                days: f.plural(i18n.m.units.days, mission.days),
                chance: likely(post.chances?.[kind] ?? 0),
              })}
            >
              <Button
                size="small"
                busy={horizon.busy}
                onclick={() => horizon.venture({ venture: "mission", kind }, m.began)}
              >
                {m.begin}
              </Button>
            </ItemRow>
          {/each}
        </div>
      {/if}
    </div>
  </Card>
{/if}

<style>
  .parts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(320px, 1fr));
    gap: var(--space-26);
  }

  .parts > div {
    display: flex;
    flex-direction: column;
    gap: var(--space-12);
    min-width: 0;
  }

  .move {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-10);
  }
</style>
