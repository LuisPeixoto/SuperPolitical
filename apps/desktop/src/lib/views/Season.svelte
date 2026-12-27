<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { PublicInfo } from "../engine/public.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import Board from "../shell/Board.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { game } from "../stores/game.svelte.ts";
  import { inWords } from "../stores/story.svelte.ts";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Loading from "../ui/Loading.svelte";
  import ScreenTitle from "../ui/ScreenTitle.svelte";
  import { tone } from "../ui/types.ts";
  import { date } from "../world/text.ts";

  /** The office of now as a season: its curve is made of what was lived in it. */
  const m = $derived(i18n.m.public.season);
  /** The engine answered. Before that, nothing is only not known yet. */
  let loaded = $state(false);
  let data = $state.raw<PublicInfo | null>(null);
  $effect(() => {
    circle.follow();
    void ask("public", {}).then((found) => ([data, loaded] = [found, true]));
  });
  const season = $derived(data?.season);
  const LONG = 48 * 30.4;
  const [WIDE, HIGH] = [1000, 260];
  const x = (day: number) => 20 + Math.min(1, (day - (season?.since ?? 0)) / LONG) * (WIDE - 40);
  /** What happens close together adds up, and calm days bring it down. */
  const curve = $derived.by(() => {
    if (!season) return [];
    const today = game.day ?? season.since;
    const points: { x: number; y: number }[] = [];
    let level = 0.14;
    for (let day = season.since; day <= today; day += Math.max(6, (today - season.since) / 60)) {
      const near = season.points.filter((one) => day - one.day >= 0 && day - one.day < 22);
      level = level * 0.72 + 0.28 * Math.min(1, 0.12 + near.reduce((sum, one) => sum + one.pull * 0.17, 0));
      points.push({ x: x(day), y: HIGH - 24 - level * (HIGH - 60) });
    }
    return points;
  });
  const marks = $derived(
    (season?.points ?? [])
      .filter((one) => one.pull >= 2)
      .slice(-8)
      .reverse(),
  );
  const office = $derived(
    season && season.office !== "none" ? i18n.m.offices[season.office as keyof typeof i18n.m.offices]?.[0] : m.office,
  );
</script>

<Board>
  {#if !loaded}
    <Loading lines={8} />
  {:else if season}
    <ScreenTitle title={fill(m.title, { office: office ?? "" })} sub={`${m.acts[season.act]}. ${m.texts[season.act]}`}>
      <span class="t-base">{fill(m.since, { day: date(season.since) })}</span>
    </ScreenTitle>
    <Card>
      <svg viewBox="0 0 {WIDE} {HIGH}" role="img" aria-label={m.acts[season.act]}>
        {#each [9, 24, 39] as month (month)}
          <path d="M{x(season.since + month * 30.4)} 10V{HIGH - 20}" stroke={tone("off")} stroke-dasharray="4 7" />
        {/each}
        {#if curve.length > 1}
          <path
            d={`M${curve.map((one) => `${one.x.toFixed(1)} ${one.y.toFixed(1)}`).join("L")}`}
            stroke={tone("you")}
            stroke-width="4"
            fill="none"
            stroke-linejoin="round"
          />
        {/if}
        {#if curve.length}<circle cx={curve.at(-1)!.x} cy={curve.at(-1)!.y} r="8" fill={tone("you")} />{/if}
      </svg>
      <div class="acts">
        {#each m.acts as act, at (at)}<strong class={["t-lead", { now: at === season.act }]}>{act}</strong>{/each}
      </div>
    </Card>
    <Card>
      <CardTitle title={m.lived} />
      {#each marks as one (one.day + inWords(one.title))}
        <div class="line t-base"><strong class="t-lead">{inWords(one.title)}</strong><span>{date(one.day)}</span></div>
      {:else}<EmptyState title={m.none} icon="character" />{/each}
    </Card>
  {/if}
</Board>

<style>
  svg {
    width: 100%;
    height: 34vh;
  }

  .acts {
    display: grid;
    grid-template-columns: 9fr 15fr 15fr 9fr;
    text-align: center;
    color: var(--muted);
  }

  .now {
    color: var(--you);
  }

  .line {
    display: flex;
    justify-content: space-between;
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  .line span {
    color: var(--muted);
  }
</style>
