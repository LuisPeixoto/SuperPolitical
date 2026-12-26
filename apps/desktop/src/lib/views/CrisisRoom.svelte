<script lang="ts">
  import { ask } from "../engine/client.ts";
  import { follow } from "../engine/follow.ts";
  import type { CrisisInfo, CrisisOption, GovernmentDetails, MinistryInfo } from "../engine/government.ts";
  import type { EventInfo } from "../engine/types.ts";
  import { fill, i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { format, game } from "../stores/game.svelte.ts";
  import { bodyName, power, said } from "../stores/power.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import CauseChain from "../ui/CauseChain.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import KeyValues from "../ui/KeyValues.svelte";
  import Meter from "../ui/Meter.svelte";
  import Panel from "../ui/Panel.svelte";
  import PortraitCard from "../ui/PortraitCard.svelte";
  import CountryPicker from "../world/CountryPicker.svelte";
  import CountryView from "../world/CountryView.svelte";
  import { story } from "../world/news.ts";
  import { portrait } from "../world/text.ts";

  /** Something that cannot wait: who is in the room, what can be done and what each way costs (GOV-01). */
  const m = $derived(i18n.m.crisis);
  const f = $derived(format());
  let chain = $state.raw<EventInfo[]>([]);
  let event = $state<number | null>(null);
  const followChain = follow<EventInfo[]>((found) => (chain = found));
  $effect(() => {
    const id = event;
    if (id !== null) followChain(String(id), () => ask("event", { id }));
  });
  const rule = (crisis: CrisisInfo) => power.rules?.crises.find((one) => one.number === crisis.kind);
  /** Who sits at the table: the ministries that know about it, and who takes care of the parliament. */
  const table: Record<string, number[]> = {
    strike: [12, 3, 2, 1],
    protest: [3, 1, 6, 2],
    epidemic: [4, 2, 5, 1],
    drought: [11, 2, 10, 6],
    food: [11, 2, 9, 6],
    energy: [7, 2, 9, 10],
    recession: [2, 12, 7, 1],
    banks: [2, 1, 3, 9],
    violence: [3, 8, 6, 5],
  };
  const room = (data: GovernmentDetails, id: string): MinistryInfo[] => {
    const wanted = (table[id] ?? [1, 2, 3, 4])
      .map((body) => data.ministries.find((post) => post.body === body))
      .filter((post) => post !== undefined);
    const others = data.ministries.filter((post) => !wanted.includes(post));
    return [...wanted, ...others].slice(0, 4);
  };
  const FINANCE = 2;
  /** What each one would do: who trusts the market and who keeps the money fear the cost, and who trusts tradition likes order. */
  function advice(post: MinistryInfo, options: CrisisOption[]): CrisisOption | undefined {
    const [market, customs] = [post.beliefs[0]! - 50, post.beliefs[1]! - 50];
    const fear = market / 3 + (post.body === FINANCE ? 14 : 0);
    const worth = (option: CrisisOption) =>
      option.chance / 3 -
      option.cost * fear +
      (option.power === "decree" ? customs / 2 : 0) +
      option.mood * (6 - market / 10);
    return [...options].sort((a, b) => worth(b) - worth(a))[0];
  }
  const best = (options: CrisisOption[]) =>
    [...options].sort((a, b) => b.chance * (b.mood + 4) - a.chance * (a.mood + 4))[0];
</script>

<CountryView question="government">
  {#snippet children(data)}
    {const kind = $derived(data.crisis ? rule(data.crisis) : undefined)}
    {#if !data.crisis || !kind}
      <div class="alone">
        <EmptyState main title={m.none} text={m.noneText} icon="government"><CountryPicker /></EmptyState>
      </div>
    {:else}
      {const crisis = $derived(data.crisis)}
      {const left = $derived(Math.max(0, crisis.due - (game.day ?? crisis.due)))}
      <div class="screen" {@attach () => void (event = crisis.event)}>
        <div class="stage">
          <WorldMap
            label={said(kind.name)}
            layer={kind.id === "violence"
              ? "violence"
              : kind.id === "epidemic"
                ? "health"
                : kind.id === "strike" || kind.id === "recession"
                  ? "idle"
                  : "mood"}
            only={data.place.id}
            selected={{ kind: "country", id: data.place.id }}
            focus={{ kind: "country", id: data.place.id }}
          />
          <div class="title">
            <Panel kind="float">
              <span class="t-caption critical">
                {fill(m.day, { count: (game.day ?? crisis.since) - crisis.since + 1 })}
              </span>
              <h1 class="t-title">{said(kind.name)}</h1>
              <CountryPicker />
            </Panel>
          </div>
        </div>
        <div class="board">
          <CardTitle title={m.room} note={data.mine ? f.plural(m.decideIn, left) : m.noOne} />
          <div class="four">
            {#each room(data, kind.id) as post (post.body)}
              <PortraitCard
                person={portrait(post.minister)}
                name={post.minister.name}
                role={bodyName(post.body)}
                height={150}
              >
                <span class="t-caption advice">
                  {fill(m.advises, { option: said(advice(post, kind.options)?.name) })}
                </span>
              </PortraitCard>
            {/each}
          </div>
          <div class="three">
            {#each kind.options as option, at (option.id)}
              {const allowed = $derived(data.mine && power.can(option.power))}
              <Card>
                <CardTitle title={said(option.name)} small />
                <p class="t-base body">{said(option.note)}</p>
                <KeyValues
                  height={34}
                  rows={[
                    {
                      label: m.cost,
                      value: option.cost ? f.compact((crisis.year * option.cost) / 100) : m.free,
                      tone: option.cost > 0 ? "critical" : "positive",
                    },
                    { label: m.mood, value: f.signed(option.mood), tone: option.mood >= 0 ? "positive" : "critical" },
                    {
                      label: m.trust,
                      value: f.signed(option.trust),
                      tone: option.trust >= 0 ? "positive" : "critical",
                    },
                  ]}
                />
                <Meter
                  label={m.chance}
                  value={option.chance}
                  text={f.percent(option.chance)}
                  tone={option.chance > 65 ? "positive" : "warning"}
                />
                {#if data.mine}
                  <Button
                    variant={option === best(kind.options) ? "primary" : "secondary"}
                    full
                    disabled={!allowed}
                    busy={power.busy}
                    onclick={() => power.act({ do: "decide", choice: at }, m.decided)}
                  >
                    {allowed ? m.decide : m.cannot}
                  </Button>
                {/if}
              </Card>
            {/each}
          </div>
          <div class="pair">
            <Card>
              <CardTitle title={m.live} small />
              {#if chain.length}
                <CauseChain
                  label={m.live}
                  causes={[...chain]
                    .reverse()
                    .slice(-4)
                    .map((one, at, all) => {
                      const { title, icon, tone } = story(one, all[at - 1]);
                      return { icon, tone, text: title };
                    })}
                />
              {/if}
            </Card>
            <Card>
              <CardTitle title={m.ifNot} small />
              <KeyValues rows={[{ label: m.mood, value: f.signed(kind.ignore), tone: "critical" }]} />
            </Card>
          </div>
        </div>
      </div>
    {/if}
  {/snippet}
</CountryView>

<style>
  .alone {
    flex: 1;
    padding: var(--page-padding);
  }

  .screen {
    flex: 1;
    min-width: 0;
    display: flex;
  }

  .stage {
    position: relative;
    width: 38%;
    flex: none;
    border-right: 1px solid var(--line);
  }

  .title {
    position: absolute;
    left: 20px;
    top: 18px;
  }

  .critical {
    color: var(--critical);
  }

  .board {
    flex: 1;
    min-width: 0;
    padding: var(--page-padding);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
  }

  .four {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-10);
  }

  .advice {
    color: var(--positive);
  }

  .three {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: var(--gap-cards);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: var(--gap-cards);
  }
</style>
