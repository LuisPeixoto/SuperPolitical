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
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import Meter from "../ui/Meter.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone, type Tone } from "../ui/types.ts";
  import { inBoth } from "../world/both.ts";
  import { placePicture } from "../ui/place.ts";

  /** What belongs to one country only. Governing Nigeria is not governing Brazil with another flag. */
  const m = $derived(i18n.m.far.ours);
  let data = $state.raw<PlanetInfo | null>(null);
  let loaded = $state(false);
  $effect(() => {
    void [game.month, circle.changed];
    void ask("planet", { country: game.subject }).then((found) => ((data = found), (loaded = true)));
  });
  const own = $derived(data?.own);
  const pictures: Record<string, string> = {
    nigeria: "street",
    france: "palace",
    tuvalu: "school",
    island: "school",
    japan: "bus",
    britain: "hospital",
  };
  const picture = $derived(own ? placePicture(pictures[own.id] ?? "square", 2, own.id.length, 3) : "");
  const low = (value: number): Tone => (value < 20 ? "critical" : value < 42 ? "warning" : "positive");
</script>

<Board>
  {#if own}
    <ScreenTitle title={inBoth(own.title)} sub={inBoth(own.sub)} />
    <img src={picture} alt="" />
    <div class="gauges">
      {#each own.gauges as one (one.name.en)}
        <Card>
          <Meter label={inBoth(one.name)} value={one.now} tone={low(one.now)} />
          {#if one.low}<span class="t-base" style:color={tone("critical")}>{inBoth(one.low)}</span>{/if}
        </Card>
      {/each}
    </div>
    <Card>
      <CardTitle title={m.acts} />
      <div class="acts">
        {#each own.acts as one, act (act)}
          <section>
            <strong class="t-card-title">{inBoth(one.name)}</strong>
            <span class="t-base muted">{one.ready ? inBoth(one.hint) : m.later}</span>
            <span class="t-detail moves">
              {#each one.gauges as by, at (at)}
                {#if by}<span style:color={tone(by > 0 ? "positive" : "critical")}>
                    {by > 0 ? "▲" : "▼"}
                    {inBoth(own.gauges[at]!.name)}
                  </span>{/if}
              {/each}
            </span>
            <Button
              full
              disabled={!data?.head || !one.ready}
              busy={circle.busy}
              onclick={() => decideFar({ planet: "own", act })}
            >
              {fill(i18n.m.far.strength, { value: one.price })}
            </Button>
          </section>
        {/each}
      </div>
    </Card>
  {:else if loaded}<EmptyState title={m.none} text={m.noneText} icon="world" />
  {:else}<Loading lines={8} />{/if}
</Board>

<style>
  img {
    width: 100%;
    height: 240px;
    object-fit: cover;
    object-position: center bottom;
    border-radius: var(--radius-card);
  }

  .gauges {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: var(--space-12);
  }

  .acts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
    gap: var(--space-12);
  }

  section {
    display: flex;
    flex-direction: column;
    gap: var(--space-10);
    padding: var(--space-16);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-card);
  }

  .moves {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: var(--space-4) var(--space-12);
  }
</style>
