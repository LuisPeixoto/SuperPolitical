<script lang="ts">
  import { i18n } from "$lib/i18n/index.svelte.ts";
  import { router } from "$lib/router.svelte.ts";
  import Shell from "$lib/shell/Shell.svelte";
  import { ask } from "$lib/engine/client.ts";
  import { game } from "$lib/stores/game.svelte.ts";
  import { life } from "$lib/stores/life.svelte.ts";
  import { race } from "$lib/stores/race.svelte.ts";
  import type { Settings } from "$lib/stores/settings.svelte.ts";
  import { music } from "$lib/music/index.svelte.ts";
  import { untrack } from "svelte";
  import { pad } from "$lib/ui/pad.svelte.ts";
  import Toaster from "$lib/ui/Toaster.svelte";
  import { toasts } from "$lib/ui/toasts.svelte.ts";
  import { fill } from "$lib/i18n/index.svelte.ts";
  import Home from "$lib/views/Home.svelte";
  import Nothing from "$lib/views/Nothing.svelte";
  import SettingsView from "$lib/views/SettingsView.svelte";
  import { parts, screenNames, type PartName } from "$lib/views/parts.ts";
  import { story } from "$lib/world/news.ts";
  import { indicatorNames } from "$lib/engine/types.ts";
  import type { AreaName } from "$lib/shell/types.ts";

  let { settings }: { settings: Settings } = $props();
  const m = $derived(i18n.m);
  const [area, second, third] = $derived(router.parts);
  const part = $derived(parts.find((name) => name === second) ?? "foundations");
  const demo = $derived(
    area === "gallery" && second === "screens" ? screenNames.find((name) => name === third) : undefined,
  );
  const areas = $derived([
    { id: "gallery", label: m.gallery.short, icon: "works", href: "#/gallery/foundations" },
    { id: "settings", label: m.areas.settings, icon: "settings", href: "#/settings" },
  ]);
  const sections = $derived(
    parts.map((name: PartName) => ({ label: m.gallery.parts[name], href: `#/gallery/${name}` })),
  );

  /** The number after the name of a screen, such as the one of the city in `/city/9467`. */
  const id = $derived(second !== undefined && /^\d+$/.test(second) ? Number(second) : null);
  // These need a world. Without one, the address goes back to the menu.
  const inGame = [
    ...["world", "country", "region", "city", "history", "news", "person", "me", "observer", "search"],
    ...["economy", "bank", "trade", "budget", "companies", "society", "services", "safety", "migration", "indicator"],
    ...["cabinet", "ministries", "laws", "vote", "works", "crisis", "state", "hall", "council", "parties"],
    ...["decisions", "month", "electorate", "campaign", "debate", "count", "transition", "found", "career"],
    ...["movements", "press", "reports", "fall"],
    ...["relations", "negotiation", "organizations", "forces", "conflicts", "conflict", "energy"],
    ...["sandbox", "legacy", "justice", "lobby", "media", "network", "intelligence"],
    ...[
      "taxes",
      "today",
      "desk",
      "matters",
      "doors",
      "promises",
      "street",
      "people",
      "menu",
      "plenary",
      "plots",
      "inside",
      "account",
      "table",
      "machine",
      "families",
      "scandal",
      "speech",
      "inner",
      "season",
      "memory",
      "charter",
      "book",
      "war",
      "planet",
      "summit",
      "ours",
      "secret",
      "calling",
      "back",
    ],
    ...["science", "environment", "culture", "market", "company", "forecasts", "advisers"],
  ];
  const lost = $derived(inGame.includes(area ?? "") && !game.open);
  $effect(() => {
    if (lost) location.hash = "/";
  });

  // The screens of the game know when they are ready by themselves; the others are ready when they open.
  function ready() {
    document.documentElement.dataset.ready = router.path;
  }
  const opened = (_: Element) => ready();

  /** The screens about one country: where they are in the rail and what opens them. */
  const about: Record<string, [AreaName, () => Promise<{ default: any }>]> = {
    desk: ["desk", () => import("$lib/views/Desk.svelte")],
    matters: ["desk", () => import("$lib/views/Matters.svelte")],
    people: ["people", () => import("$lib/views/People.svelte")],
    plots: ["people", () => import("$lib/views/Plots.svelte")],
    account: ["people", () => import("$lib/views/Account.svelte")],
    inside: ["politics", () => import("$lib/views/Inside.svelte")],
    doors: ["people", () => import("$lib/views/Doors.svelte")],
    promises: ["people", () => import("$lib/views/Promises.svelte")],
    menu: ["more", async () => ({ default: Nothing })],
    table: ["economy", () => import("$lib/views/Table.svelte")],
    machine: ["government", () => import("$lib/views/Machine.svelte")],
    families: ["society", () => import("$lib/views/Families.svelte")],
    scandal: ["news", () => import("$lib/views/Scandal.svelte")],
    speech: ["news", () => import("$lib/views/Speech.svelte")],
    inner: ["character", () => import("$lib/views/Inner.svelte")],
    season: ["character", () => import("$lib/views/Season.svelte")],
    memory: ["society", () => import("$lib/views/Memory.svelte")],
    charter: ["government", () => import("$lib/views/Charter.svelte")],
    book: ["character", () => import("$lib/views/Book.svelte")],
    war: ["defense", () => import("$lib/views/War.svelte")],
    planet: ["world", () => import("$lib/views/Planet.svelte")],
    summit: ["diplomacy", () => import("$lib/views/Summit.svelte")],
    ours: ["government", () => import("$lib/views/Ours.svelte")],
    secret: ["defense", () => import("$lib/views/Secret.svelte")],
    calling: ["character", () => import("$lib/views/Calling.svelte")],
    back: ["desk", () => import("$lib/views/Back.svelte")],
    economy: ["economy", () => import("$lib/views/Economy.svelte")],
    bank: ["economy", () => import("$lib/views/Bank.svelte")],
    trade: ["economy", () => import("$lib/views/Trade.svelte")],
    budget: ["government", () => import("$lib/views/Budget.svelte")],
    taxes: ["government", () => import("$lib/views/Taxes.svelte")],
    companies: ["business", () => import("$lib/views/Companies.svelte")],
    society: ["society", () => import("$lib/views/Society.svelte")],
    services: ["society", () => import("$lib/views/Services.svelte")],
    safety: ["society", () => import("$lib/views/Safety.svelte")],
    migration: ["society", () => import("$lib/views/Migration.svelte")],
    cabinet: ["government", () => import("$lib/views/Cabinet.svelte")],
    works: ["government", () => import("$lib/views/Works.svelte")],
    crisis: ["government", () => import("$lib/views/CrisisRoom.svelte")],
    council: ["government", () => import("$lib/views/Council.svelte")],
    parties: ["politics", () => import("$lib/views/Parties.svelte")],
    decisions: ["statistics", () => import("$lib/views/Decisions.svelte")],
    reports: ["statistics", () => import("$lib/views/Reports.svelte")],
    electorate: ["politics", () => import("$lib/views/Electorate.svelte")],
    campaign: ["politics", () => import("$lib/views/Campaign.svelte")],
    debate: ["politics", () => import("$lib/views/Debate.svelte")],
    transition: ["politics", () => import("$lib/views/Transition.svelte")],
    found: ["politics", () => import("$lib/views/FoundParty.svelte")],
    justice: ["government", () => import("$lib/views/Justice.svelte")],
    lobby: ["politics", () => import("$lib/views/Lobby.svelte")],
    media: ["news", () => import("$lib/views/Media.svelte")],
    network: ["news", () => import("$lib/views/Network.svelte")],
    intelligence: ["defense", () => import("$lib/views/Intelligence.svelte")],
    science: ["economy", () => import("$lib/views/Science.svelte")],
    environment: ["society", () => import("$lib/views/Environment.svelte")],
    culture: ["society", () => import("$lib/views/Culture.svelte")],
    market: ["business", () => import("$lib/views/Market.svelte")],
    company: ["business", () => import("$lib/views/Firm.svelte")],
    forecasts: ["statistics", () => import("$lib/views/Forecasts.svelte")],
    career: ["character", () => import("$lib/views/CareerView.svelte")],
    movements: ["character", () => import("$lib/views/Movements.svelte")],
    press: ["news", () => import("$lib/views/Press.svelte")],
    relations: ["diplomacy", () => import("$lib/views/Relations.svelte")],
    forces: ["defense", () => import("$lib/views/Forces.svelte")],
    energy: ["economy", () => import("$lib/views/Energy.svelte")],
  };
  /** The screens of the government that open one thing by its number: a law, a ministry, a region, a city. */
  const oneOf: Record<string, [string, () => Promise<{ default: any }>, AreaName?]> = {
    count: ["number", () => import("$lib/views/Count.svelte"), "politics"],
    negotiation: ["number", () => import("$lib/views/Negotiation.svelte"), "diplomacy"],
    organizations: ["bloc", () => import("$lib/views/Organizations.svelte"), "diplomacy"],
    conflicts: ["number", () => import("$lib/views/Conflicts.svelte"), "defense"],
    conflict: ["number", () => import("$lib/views/Conflict.svelte"), "defense"],
    laws: ["law", () => import("$lib/views/Laws.svelte")],
    vote: ["number", () => import("$lib/views/Vote.svelte")],
    ministries: ["body", () => import("$lib/views/Ministries.svelte")],
    state: ["region", () => import("$lib/views/StateHall.svelte")],
    hall: ["town", () => import("$lib/views/Hall.svelte")],
  };
  const indicator = $derived(indicatorNames.find((name) => name === second) ?? "inflation");

  // What stops the time goes to the engine when the player changes it, and when a game opens.
  $effect(() => {
    const { stops, stopsHere } = settings.choices;
    const chosen = { ...stops };
    if (!game.id || game.shared) return;
    void (game.pulse.mode === "career" ? ask("person", { id: null }) : Promise.reject())
      .then((me) => me.country.id)
      .catch(() => null)
      .then((mine) => game.stops({ ...chosen, country: stopsHere ? mine : null }))
      .catch(() => {});
  });

  // Each part of the game has its music, and a new office has one of its own.
  $effect(() => music.follow(area ?? "", settings.choices.music));
  $effect(() => music.stand(area ?? "", settings.choices.places));
  $effect(() => pad.start(() => void (game.open && !game.shared && game.advance("day").catch(() => {}))));
  // What was reached stays on this computer, whatever happens to the game.
  $effect(() => {
    void game.month;
    if (!game.open || game.pulse.mode !== "career") return;
    void ask("back", {}).then(
      (found) => {
        const all = untrack(() => settings.choices.medals);
        const fresh = (found?.medals ?? []).filter((one) => !all.includes(one));
        if (!fresh.length) return;
        void settings.change({ medals: [...all, ...fresh] });
        const names = m.ways.medals.all as Record<string, string[]>;
        for (const one of fresh)
          if (names[one]) toasts.show(`${m.ways.medals.title}: ${names[one][0]}`, { tone: "positive" });
      },
      () => {},
    );
  });
  // When nothing moves for some minutes, three ideas are one click away. It is said once in each visit.
  let helped = false;
  $effect(() => {
    void [router.path, game.day];
    if (helped || !game.open || game.pulse.mode !== "career" || area === "back") return;
    const later = setTimeout(() => {
      if (document.hidden) return;
      helped = true;
      toasts.show(m.ways.back.stuck, { action: { label: m.ways.back.show, run: () => (location.hash = "/back") } });
    }, 240_000);
    return () => clearTimeout(later);
  });
  let won: number | null | undefined;
  $effect(() => {
    const now = race.career?.transition ? race.career.transition.starts : null;
    if (won !== undefined && now !== null && won === null) music.mark("09");
    won = now;
  });

  // Why the time stopped, and what goes wrong with a save, are said wherever the player is.
  let told: number | null = null;
  $effect(() => {
    const event = game.stoppedBy;
    if (event === null || event === told) return;
    told = event;
    void ask("event", { id: event }).then(([first, second]) => {
      if (!first) return;
      const run = () => (location.hash = `/news/${event}`);
      toasts.show(fill(m.time.stopped, { event: story(first, second).title }), {
        tone: "warning",
        action: { label: m.news.why, run },
      });
    });
  });
  // A day with something to live opens by itself, once.
  let lived: number | undefined;
  let livedIn: string | undefined;
  $effect(() => {
    const { scene, day, speed, advancing } = game.pulse;
    if (day === undefined || day === lived) return;
    // A game that was just opened shows what was asked for. Only a new day takes the player to it.
    if (lived === undefined || game.id !== livedIn) return void ([lived, livedIn] = [day, game.id]);
    if (!scene || speed || advancing) return;
    lived = day;
    // Whoever waits for a vote waits until it ends.
    if (area !== "today" && area !== "plenary") location.hash = "/today";
  });
  // After a whole month was asked for, the summary of it is one click away.
  let month: string | undefined;
  $effect(() => {
    if (game.pulse.advancing) return;
    const now = game.month;
    if (month !== undefined && now !== undefined && now !== month && game.speedNow === 0 && game.home !== null)
      toasts.show(m.month.ready, {
        action: { label: m.month.title, run: () => (location.hash = "/month") },
      });
    month = now;
  });
  // The end of an office or of a race is read once, on a page of its own.
  let fallen: number | null = null;
  $effect(() => {
    const fall = race.career?.fall;
    if (!fall || fall.seen || fall.event === fallen) return;
    if (game.speedNow === 0 && !game.pulse.advancing && area !== "fall" && area !== "count") {
      fallen = fall.event;
      toasts.show(m.votes.fall.titles[fall.kind]!, {
        tone: "warning",
        action: { label: m.news.why, run: () => (location.hash = "/fall") },
      });
    }
  });
  // When a life ends, somebody is chosen to go on. The time does not pass without anybody.
  let chosen = false;
  $effect(() => {
    if (!life.waiting) return void (chosen = false);
    if (chosen || area === "legacy") return;
    chosen = true;
    toasts.show(m.lives.legacy.waiting, {
      tone: "warning",
      action: { label: m.lives.me.legacy, run: () => (location.hash = "/legacy") },
    });
  });
  // A debate does not wait.
  let debated: number | null = null;
  $effect(() => {
    const today = race.campaign?.debates.some((one) => one.day === game.day && !one.done) ? game.day! : null;
    if (today === null || today === debated || area === "debate" || area === "campaign") return;
    debated = today;
    toasts.show(m.votes.campaign.debateToday, {
      tone: "warning",
      action: { label: m.votes.campaign.enter, run: () => (location.hash = "/debate") },
    });
  });
  /** F11 is what every game and every browser uses. */
  function fullscreenKey(event: KeyboardEvent) {
    if (event.key !== "F11" || event.repeat) return;
    event.preventDefault();
    void settings.fullscreen(!settings.choices.fullscreen);
  }
  let warned = "";
  $effect(() => {
    const problem = game.saveProblem;
    if (problem && problem !== warned) toasts.show(`${m.time.saveProblem}. ${problem}`, { tone: "critical" });
    warned = problem;
  });
</script>

<svelte:window onkeydown={fullscreenKey} />

{#snippet framed(name: AreaName, section: string, load: () => Promise<{ default: any }>, props: object)}
  {#await import("$lib/views/Frame.svelte") then { default: Frame }}
    <Frame {settings} area={name} {section}>
      {#await load() then { default: View }}<div class="screen" {@attach opened}><View {...props} /></div>{/await}
    </Frame>
  {/await}
{/snippet}
{#snippet alone(load: () => Promise<{ default: any }>)}
  {#await load() then { default: View }}<div class="screen" {@attach opened}><View /></div>{/await}
{/snippet}

{#key area === "news" || area === "ministries" || area === "laws" || area === "count" || area === "indicator" || area === "country" || area === "region" ? area.replace("region", "country") : router.path}
  {#if demo}
    {#await import("$lib/demo/Demo.svelte") then { default: Demo }}<div class="screen" {@attach opened}>
        <Demo screen={demo} />
      </div>{/await}
  {:else if area === "gallery"}
    <Shell homeHref="#/" {areas} area="gallery" {sections} section={`#/gallery/${part}`}>
      {#await import("$lib/views/Gallery.svelte") then { default: Gallery }}<div class="screen" {@attach opened}>
          <Gallery {part} />
        </div>{/await}
    </Shell>
  {:else if area === "new" && second === "character"}
    {@render alone(() => import("$lib/views/CreateCharacter.svelte"))}
  {:else if area === "new" && second === "world"}
    {@render alone(() => import("$lib/views/NewGame.svelte"))}
  {:else if area === "new" && second === "past"}
    {@render alone(() => import("$lib/views/NewPast.svelte"))}
  {:else if area === "new"}
    {@render alone(() => import("$lib/views/NewLife.svelte"))}
  {:else if area === "workshop"}
    {#await import("$lib/views/Workshop.svelte") then { default: Workshop }}<div class="screen" {@attach opened}>
        <Workshop {settings} />
      </div>{/await}
  {:else if area === "creating"}
    {@render alone(() => import("$lib/views/Creating.svelte"))}
  {:else if lost}
    <div class="screen"><Home /></div>
  {:else if area === "today"}
    {@render alone(() => import("$lib/views/Today.svelte"))}
  {:else if area === "plenary" && id !== null}
    {#await import("$lib/views/Plenary.svelte") then { default: Plenary }}<div class="screen" {@attach opened}>
        <Plenary number={id} />
      </div>{/await}
  {:else if area === "street"}
    {@render alone(() => import("$lib/views/Street.svelte"))}
  {:else if area === "observer"}
    {@render alone(() => import("$lib/views/Observer.svelte"))}
  {:else if area === "search"}
    {@render alone(() => import("$lib/views/Search.svelte"))}
  {:else if area === "world"}
    {@render framed("world", "#/world", () => import("$lib/views/World.svelte"), {})}
  {:else if (area === "country" || area === "region") && id !== null}
    {const country = $derived(area === "country" ? id : game.countryOf(id))}
    {@render framed("world", `#/country/${country}`, () => import("$lib/views/Country.svelte"), {
      country,
      region: area === "region" ? id : null,
    })}
  {:else if area === "city" && id !== null}
    {@render framed("world", `#/city/${id}`, () => import("$lib/views/City.svelte"), { town: id })}
  {:else if area === "history"}
    {@render framed("world", "#/history", () => import("$lib/views/History.svelte"), {})}
  {:else if area && about[area]}
    {@render framed(about[area][0], `#/${area}`, about[area][1], {})}
  {:else if area && oneOf[area]}
    {@render framed(oneOf[area][2] ?? "government", `#/${area}`, oneOf[area][1], { [oneOf[area][0]]: id })}
  {:else if area === "advisers"}
    {@render framed("character", "#/advisers", () => import("$lib/views/Advisers.svelte"), { settings })}
  {:else if area === "legacy"}
    {@render alone(() => import("$lib/views/Legacy.svelte"))}
  {:else if area === "scenarios"}
    {@render alone(() => import("$lib/views/Scenarios.svelte"))}
  {:else if area === "shared"}
    {@render alone(() => import("$lib/views/Shared.svelte"))}
  {:else if area === "sandbox"}
    {@render alone(() => import("$lib/views/Sandbox.svelte"))}
  {:else if area === "fall"}
    {@render alone(() => import("$lib/views/Fall.svelte"))}
  {:else if area === "month"}
    {@render alone(() => import("$lib/views/Month.svelte"))}
  {:else if area === "indicator"}
    {@render framed("statistics", "#/indicator", () => import("$lib/views/Indicator.svelte"), { name: indicator })}
  {:else if area === "news"}
    {@render framed("news", "#/news", () => import("$lib/views/News.svelte"), { event: id })}
  {:else if area === "person" && id !== null}
    {@render framed("world", "", () => import("$lib/views/Person.svelte"), { id })}
  {:else if area === "me"}
    {@render framed("character", "#/me", () => import("$lib/views/Me.svelte"), {})}
  {:else if area === "games" && game.open}
    {@render framed("settings", "#/games", () => import("$lib/views/Games.svelte"), {})}
  {:else if area === "games"}
    {@render alone(() => import("$lib/views/Games.svelte"))}
  {:else if area === "settings" && game.open}
    {@render framed("settings", "#/settings", async () => ({ default: SettingsView }), { settings })}
  {:else if area === "settings"}
    <Shell
      homeHref="#/"
      {areas}
      area="settings"
      sections={[{ label: m.settings.title, href: "#/settings" }]}
      section="#/settings"
    >
      <div class="screen" {@attach opened}><SettingsView {settings} /></div>
    </Shell>
  {:else}
    <div class="screen" {@attach opened}><Home /></div>
  {/if}
{/key}
<Toaster />

<style>
  .screen {
    height: 100%;
    width: 100%;
    min-width: 0;
    display: flex;
    animation: open var(--motion-base) var(--easing);
  }

  @keyframes open {
    from {
      opacity: 0;
    }
  }

  .screen > :global(main) {
    flex: 1;
  }

  .screen > :global(.shell) {
    flex: 1;
    min-width: 0;
  }
</style>
