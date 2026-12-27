<script lang="ts">
  import { ask } from "../engine/client.ts";
  import type { StoryAnswers, StoryInfo } from "../engine/story.ts";
  import type { PlaceId } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import WorldMap from "../map/WorldMap.svelte";
  import { circle } from "../stores/circle.svelte.ts";
  import { format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { faceOf, inWords } from "../stores/story.svelte.ts";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import CardTitle from "../ui/CardTitle.svelte";
  import { cityPicture } from "../ui/city.ts";
  import Icon from "../ui/Icon.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Portrait from "../ui/Portrait.svelte";
  import Tag from "../ui/Tag.svelte";
  import { tone } from "../ui/types.ts";
  import Going from "../world/circle/Going.svelte";
  import { date } from "../world/text.ts";

  /** Where the player works: their place on the map, this day, what waits for them and what they began. It changes with the office. */
  const m = $derived(i18n.m.circle.desk);
  const d = $derived(i18n.m.play.day);
  let day = $state.raw<StoryInfo | null>(null);
  let matters = $state.raw<StoryAnswers["matters"]>(null);
  let home = $state.raw<PlaceId & { name: string }>();
  let people = $state(300_000);
  $effect(() => {
    circle.follow();
    void Promise.all([ask("story", {}), ask("matters", {})]).then((found) => ([day, matters] = found));
  });
  $effect(() => {
    void game.month;
    const place = power.office?.place;
    if (place) home = { kind: place.kind, id: place.id, name: game.name(place) };
    else
      void ask("person", { id: null }).then((me) => {
        if (me.home) home = { kind: "town", id: me.home.id, name: game.name(me.home) };
      });
  });
  $effect(() => {
    if (home?.kind === "town") void ask("place", home).then((place) => (people = place.people.total));
  });
  const going = $derived(matters?.matters.filter((one) => one.state === 0) ?? []);
  const openings = $derived(matters?.openings ?? []);
  const city = $derived(home?.kind === "town" ? cityPicture(home.id, people) : null);
  /** What the town asks for, where it is asked. */
  const icons = ["health", "education", "logistics", "environment", "energy", "social", "safety", "infrastructure"];
  const over = $derived(matters?.matters.filter((one) => one.state === 1) ?? []);
  const pins = $derived(
    city
      ? [
          ...going.map((one) => ({ goal: one.goal, on: true })),
          ...openings.map((one) => ({ goal: one.goal, on: false })),
          // What was done stays on the map of the city.
          ...over.map((one) => ({ goal: one.goal, on: false, done: true })),
        ]
          .slice(0, city.spots.length)
          .map((one, k) => ({ ...one, spot: city.spots[k]!, icon: icons[one.goal.service ?? 5]! }))
      : [],
  );
  const title = $derived(m.titles[power.office?.level ?? "none"]);
  const waiting = $derived(day?.cards.filter((card) => card.state === 0) ?? []);
  const promises = $derived([...(day?.promises ?? [])].sort((a, b) => a.due - b.due).slice(0, 3));
  /** What this office does, one click away. */
  const tools = $derived<[string, string][]>(
    !power.office
      ? [
          [i18n.m.votes.race.nav.career, "#/career"],
          [i18n.m.navGovernment.parties, "#/parties"],
          [i18n.m.votes.race.nav.movements, "#/movements"],
          [i18n.m.votes.race.nav.campaign, "#/campaign"],
        ]
      : power.office.level === "town"
        ? power.office.governs
          ? [
              [i18n.m.navGovernment.hall, "#/hall"],
              [i18n.m.navGovernment.works, "#/works"],
              [i18n.m.votes.race.nav.campaign, "#/campaign"],
            ]
          : [
              [i18n.m.navGovernment.council, "#/council"],
              [i18n.m.navGovernment.hall, "#/hall"],
              [i18n.m.votes.race.nav.campaign, "#/campaign"],
            ]
        : power.office.level === "region"
          ? [
              [i18n.m.navGovernment.state, "#/state"],
              [i18n.m.navGovernment.works, "#/works"],
              [i18n.m.navGovernment.crisis, "#/crisis"],
            ]
          : [
              [i18n.m.navGovernment.cabinet, "#/cabinet"],
              [i18n.m.navGovernment.vote, "#/vote"],
              [i18n.m.play.taxes.nav, "#/taxes"],
              [i18n.m.navGovernment.crisis, "#/crisis"],
            ],
  );
</script>

<div class="map">
  {#if home}
    {#if city}
      <img class="city" src={city.picture} alt={i18n.m.world.map} />
      {#each pins as pin (pin.goal.id)}
        <a
          class={["pin", { on: pin.on, done: "done" in pin }]}
          href="#/matters"
          style:left={`${pin.spot.x * 100}%`}
          style:top={`${pin.spot.y * 100}%`}
        >
          <Icon name={pin.icon} size={20} />
          <span class="t-detail">{inWords(pin.goal.title)}</span>
        </a>
      {/each}
    {:else}
      <WorldMap label={i18n.m.world.map} focus={home} selected={home} mine={game.home} />
    {/if}
    <div class="plate">
      <h1 class="t-title-side">{title}</h1>
      <span class="t-base">{home.name}</span>
      <Button size="small" href={`#/${home.kind === "town" ? "city" : home.kind}/${home.id}`}>{m.openMap}</Button>
    </div>
  {/if}
</div>
<div class="board">
  <Card>
    <CardTitle title={m.today} note={waiting.length ? undefined : m.lived} />
    {#each waiting.slice(0, 3) as card (card.scene)}
      <div class="line">
        {#if card.cast[0]}<Portrait
            person={faceOf(card.cast[0])}
            name={card.cast[0].person.name}
            size={48}
            silent
          />{/if}
        <span class="words">
          <strong class="t-lead">
            {card.pull > 1 && card.slot > (day?.hour ?? 0) ? d.later : inWords(card.title)}
          </strong>
          <span class="t-detail">{inWords(card.teaser)}</span>
        </span>
        <Tag text={d.slots[card.slot]!} />
      </div>
    {/each}
    <div><Button variant="primary" size="large" href="#/today">{waiting.length ? m.live : d.nav}</Button></div>
  </Card>
  <Card>
    <CardTitle title={m.going} />
    {#each going as matter (matter.goal.id)}<Going {matter} short />{:else}
      {#if !openings.length}<EmptyState title={m.nothing} text={m.nothingText} icon="works" />{/if}
    {/each}
    {#each openings.slice(0, 3 - Math.min(2, going.length)) as open (open.goal.id)}
      <div class="line">
        <span class="words">
          <strong class="t-lead">{inWords(open.goal.title)}</strong>
          <span class="t-detail">{inWords(open.goal.text)}</span>
        </span>
        <span class="t-detail" style:color={tone("warning")}>{date(open.until)}</span>
      </div>
    {/each}
    <div><Button href="#/matters">{m.begin}</Button></div>
  </Card>
  <Card>
    <CardTitle title={m.promises} />
    {#each promises as one, k (k)}
      <div class="line">
        <span class="words">
          <strong class="t-lead">{inWords(one.text)}</strong><span class="t-detail">{one.to.name}</span>
        </span>
        <span class="t-detail" style:color={tone(one.due - (game.day ?? 0) < 15 ? "critical" : "muted")}>
          {format().plural(m.left, Math.max(0, one.due - (game.day ?? 0)))}
        </span>
      </div>
    {:else}<p class="t-base">{m.noPromise}</p>{/each}
  </Card>
  <nav aria-label={m.also}>
    {#each tools as [label, href] (href)}<Button {href}>{label}</Button>{/each}
    <Button href="#/street">{i18n.m.circle.nav.street}</Button>
    <Button href="#/doors">{i18n.m.circle.nav.doors}</Button>
  </nav>
</div>

<style>
  .map {
    position: relative;
    flex: 1 1 42%;
    min-width: 0;
  }

  .city {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .pin {
    position: absolute;
    transform: translate(-50%, -50%);
    max-width: 210px;
    display: flex;
    align-items: center;
    gap: var(--space-8);
    padding: var(--space-8) var(--space-12);
    color: var(--ink);
    background: var(--overlay);
    border: 2px solid var(--warning);
    border-radius: var(--radius-card);
    text-decoration: none;
  }

  .pin.on {
    border-color: var(--you);
  }

  .pin.done {
    border-color: var(--positive);
  }

  .pin:hover {
    background: var(--raised);
  }

  .plate {
    position: absolute;
    left: var(--space-20);
    top: var(--space-20);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-8);
    padding: var(--space-14) var(--space-18);
    background: var(--overlay);
    border: 1px solid var(--line);
    border-radius: var(--radius-nav);
  }

  .board {
    flex: 1 1 58%;
    min-width: 560px;
    padding: var(--page-padding);
    display: flex;
    flex-direction: column;
    gap: var(--gap-cards);
    overflow-y: auto;
  }

  .board > :global(*) {
    flex-shrink: 0;
  }

  .line {
    display: flex;
    align-items: center;
    gap: var(--space-14);
    padding: var(--space-10) 0;
    border-top: 1px solid var(--line);
  }

  .words {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .words .t-detail,
  p {
    margin: 0;
    color: var(--body);
  }

  nav {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-8);
  }
</style>
