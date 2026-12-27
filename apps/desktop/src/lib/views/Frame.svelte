<script lang="ts">
  import { untrack } from "svelte";
  import { paceText } from "../world/expansion.ts";
  import type { Snippet } from "svelte";
  import { ask } from "../engine/client.ts";
  import type { Answers, EconomySummary, IndicatorName, SummaryName } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Shell from "../shell/Shell.svelte";
  import type { Area, AreaName, HeaderFigure, Section } from "../shell/types.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import { power } from "../stores/power.svelte.ts";
  import { race } from "../stores/race.svelte.ts";
  import { world } from "../stores/world.svelte.ts";
  import { horizon } from "../stores/horizon.svelte.ts";
  import { institutions } from "../stores/institutions.svelte.ts";
  import { life } from "../stores/life.svelte.ts";
  import type { Settings } from "../stores/settings.svelte.ts";
  import type { Tone } from "../ui/types.ts";
  import { changeOf, valueOf } from "../world/economy.ts";
  import MenuView from "./MenuView.svelte";
  import { portrait, profession, summary } from "../world/text.ts";

  /** The frame of every screen of an open game: who plays, how the world is, the clock and where to go. */
  let {
    settings,
    area,
    section,
    children,
  }: { settings: Settings; area: AreaName; section: string; children: Snippet } = $props();

  const m = $derived(i18n.m);
  /** Somebody who lives a life here, and does not only watch the world or change it by hand. */
  const playing = $derived(game.pulse.mode === "career");
  /** The room where this office works. */
  const room = $derived(
    power.office?.level === "town"
      ? power.office.governs
        ? "#/hall"
        : "#/council"
      : power.office?.level === "region"
        ? "#/state"
        : "#/cabinet",
  );
  let me = $state.raw<Answers["person"] | null>(null);
  let numbers = $state.raw<Answers["summary"] | null>(null);

  $effect(() => {
    void [game.day, game.id];
    if (!game.open) return;
    // Only a new day or another game asks again. What the stores read on the way would ask at every beat of the clock.
    untrack(() => {
      void Promise.all([
        power.load(),
        race.load(),
        world.load(),
        life.load(),
        institutions.load(),
        horizon.load(),
      ]).catch(() => {});
      void (async () => {
        me = await ask("person", { id: null }).catch(() => null);
        game.home = me?.country.id ?? null;
        numbers = await ask("summary", { country: me?.country.id ?? null }).catch(() => null);
      })();
    });
  });

  // Of a country, its economy (INT-03). Of the world alone, its people.
  const money: { name: EconomySummary; opens: IndicatorName; tone: Tone; essential?: boolean }[] = [
    { name: "product", opens: "product", tone: "positive", essential: true },
    { name: "inflation", opens: "inflation", tone: "warning", essential: true },
    { name: "idle", opens: "idle", tone: "party-1", essential: true },
    { name: "policy", opens: "policy", tone: "party-2" },
    { name: "dollar", opens: "dollar", tone: "party-3" },
    { name: "debt", opens: "debt", tone: "warning" },
    { name: "approval", opens: "approval", tone: "you", essential: true },
  ];
  const lived = $derived(
    numbers?.approval
      ? money.map(({ name, opens, tone, essential }): HeaderFigure => {
          const told = numbers![name]!;
          return {
            label: m.summary[name],
            value: valueOf(name, told.value, numbers!.money?.code ?? "USD"),
            change: changeOf(name, told),
            tone,
            trend: told.trend.length > 1 ? told.trend : [told.value, told.value],
            essential,
            href: `#/indicator/${opens}`,
          };
        })
      : [],
  );
  const names: readonly SummaryName[] = ["people", "births", "deaths", "children", "old"];
  /** Below a state, what matters in the header is one's own: strength, name, money and how the town sees who governs the country. */
  const own = $derived.by((): HeaderFigure[] => {
    const [office, career] = [power.office, race.career];
    if (!playing || !career || (office && office.level !== "town")) return [];
    const one = (label: string, value: string, now: number, tone: Tone, href: string): HeaderFigure => ({
      label,
      value,
      tone,
      trend: [now, now],
      essential: true,
      href,
    });
    const [strength, fame] = [office?.capital ?? career.strength, office?.fame ?? career.town];
    return [
      one(m.play.header.strength, format().number(strength), strength, "you", "#/matters"),
      one(m.play.header.fame, format().percent(fame), fame, "positive", "#/promises"),
      one(m.play.header.savings, format().compact(career.savings), career.savings, "warning", "#/career"),
      ...lived.filter((figure) => figure.href === "#/indicator/inflation" || figure.href === "#/indicator/idle"),
    ];
  });
  const figures = $derived<HeaderFigure[]>(
    own.length
      ? own
      : lived.length
        ? lived
        : numbers
          ? names.map((name) => {
              const { value, change, trend } = numbers![name];
              return {
                label: m.summary[name],
                value: summary(name, value),
                change: change === null ? undefined : `${format().signed(change)}${name === "people" ? "%" : ""}`,
                tone:
                  name === "deaths"
                    ? "critical"
                    : name === "old"
                      ? "warning"
                      : name === "people"
                        ? "party-1"
                        : "positive",
                trend: trend.length > 1 ? trend : [value, value],
                essential: name === "people" || name === "births" || name === "deaths",
              };
            })
          : [],
  );
  const day = $derived(game.day === undefined ? null : asDate(game.day));
  const date = $derived(
    day
      ? {
          day: format().date(day),
          // The time of a shared world is of everybody, so there is nothing to press.
          time: game.shared
            ? game.shared.paused
              ? m.expansion.shared.paused
              : paceText(game.shared.seconds)
            : format().weekday(day),
        }
      : undefined,
  );
  /** What the player is called: by the office, when there is one. */
  function duty(me: Answers["person"]): string {
    if (!me.alive) return m.modes.observer;
    return power.office
      ? m.offices[power.office.office as keyof typeof m.offices][me.female ? 0 : 1]!
      : profession(me, me.traits);
  }
  const player = $derived(me ? { person: portrait(me), name: me.name, role: duty(me) } : undefined);

  const everywhere = $derived<(Area & { id: AreaName })[]>([
    ...(playing
      ? ([
          { id: "desk", label: m.circle.nav.desk, icon: "politics", href: "#/desk" },
          { id: "people", label: m.circle.nav.people, icon: "society", href: "#/people" },
        ] as const)
      : []),
    { id: "world", label: m.areas.world, icon: "world", href: "#/world" },
    { id: "government", label: m.nav.government, icon: "government", href: room },
    { id: "politics", label: m.navGovernment.politics, icon: "elections", href: "#/parties" },
    { id: "economy", label: m.nav.economy, icon: "economy", href: "#/economy" },
    { id: "society", label: m.nav.society, icon: "population", href: "#/society" },
    { id: "diplomacy", label: m.affairs.nav.diplomacy, icon: "diplomacy", href: "#/relations" },
    { id: "defense", label: m.affairs.nav.defense, icon: "defense", href: "#/forces" },
    { id: "business", label: m.nav.business, icon: "business", href: "#/companies" },
    { id: "news", label: m.areas.news, icon: "news", href: "#/news" },
    ...(me ? [{ id: "character" as const, label: m.areas.character, icon: "character", href: "#/me" }] : []),
    { id: "statistics", label: m.nav.statistics, icon: "statistics", href: "#/indicator/inflation" },
    ...(playing ? [{ id: "more" as const, label: m.circle.nav.more, icon: "search", href: "#/menu" }] : []),
    { id: "settings", label: m.areas.settings, icon: "settings", href: "#/settings" },
  ]);
  /** A menu has what this office uses. The rest is public and one click away, and the area that is open is never out of it. */
  const always: readonly AreaName[] = ["desk", "people", "world", "politics", "news", "character", "more", "settings"];
  const byLevel: Record<string, readonly AreaName[]> = {
    none: [],
    town: ["government", "society"],
    region: ["government", "society", "economy"],
    nation: ["government", "economy", "society", "diplomacy", "defense"],
  };
  const areas = $derived(
    playing
      ? everywhere.filter(({ id }) => [...always, ...byLevel[power.office?.level ?? "none"]!, area].includes(id))
      : everywhere,
  );
  const chosen = $derived(game.subject);
  const everything = $derived<Record<AreaName, Section[]>>({
    desk: [
      { label: m.circle.nav.desk, href: "#/desk" },
      { label: m.play.day.nav, href: "#/today" },
      { label: m.circle.nav.matters, href: "#/matters" },
      { label: m.ways.nav.back, href: "#/back" },
      { label: m.circle.nav.street, href: "#/street" },
    ],
    people: [
      { label: m.circle.nav.people, href: "#/people" },
      { label: m.circle.nav.plots, href: "#/plots" },
      { label: m.circle.nav.doors, href: "#/doors" },
      { label: m.circle.nav.promises, href: "#/promises" },
      { label: m.circle.nav.account, href: "#/account" },
    ],
    more: [{ label: m.circle.menu.title, href: "#/menu" }],
    world: [
      { label: m.world.planet, href: "#/world" },
      { label: m.far.nav.planet, href: "#/planet" },
      { label: game.countryName(chosen), href: `#/country/${chosen}` },
      ...(game.town === null ? [] : [{ label: m.world.city, href: `#/city/${game.town}` }]),
      ...(game.shared
        ? [{ label: m.expansion.shared.title, href: "#/shared" }]
        : [{ label: m.world.history, href: "#/history" }]),
    ],
    government: [
      ...(power.office?.level === "town"
        ? power.office.governs
          ? [{ label: m.navGovernment.hall, href: "#/hall" }]
          : [{ label: m.navGovernment.council, href: "#/council" }]
        : []),
      { label: m.navGovernment.cabinet, href: "#/cabinet" },
      { label: m.navGovernment.ministries, href: "#/ministries" },
      { label: m.navGovernment.laws, href: "#/laws" },
      { label: m.navGovernment.vote, href: "#/vote" },
      { label: m.nav.budget, href: "#/budget" },
      { label: m.play.taxes.nav, href: "#/taxes" },
      { label: m.navGovernment.works, href: "#/works" },
      { label: m.supply.nav.machine, href: "#/machine" },
      { label: m.regimes.nav.charter, href: "#/charter" },
      { label: m.far.nav.ours, href: "#/ours" },
      { label: m.institutions.nav.justice, href: "#/justice" },
      { label: m.navGovernment.crisis, href: "#/crisis" },
      { label: m.navGovernment.state, href: "#/state" },
      ...(power.office?.level === "town" && power.office.governs
        ? []
        : [{ label: m.navGovernment.hall, href: "#/hall" }]),
    ],
    politics: [
      { label: m.navGovernment.parties, href: "#/parties" },
      ...(playing ? [{ label: m.circle.nav.inside, href: "#/inside" }] : []),
      { label: m.institutions.nav.lobby, href: "#/lobby" },
      { label: m.votes.race.nav.electorate, href: "#/electorate" },
      ...(me ? [{ label: m.votes.race.nav.campaign, href: "#/campaign" }] : []),
      ...(race.campaign ? [{ label: m.votes.race.nav.debate, href: "#/debate" }] : []),
      { label: m.votes.race.nav.count, href: "#/count" },
      ...(race.career?.transition ? [{ label: m.votes.race.nav.transition, href: "#/transition" }] : []),
      ...(me ? [{ label: m.votes.race.nav.found, href: "#/found" }] : []),
    ],
    economy: [
      { label: m.nav.dashboard, href: "#/economy" },
      { label: m.supply.nav.table, href: "#/table" },
      { label: m.nav.bank, href: "#/bank" },
      { label: m.nav.trade, href: "#/trade" },
      { label: m.affairs.nav.energy, href: "#/energy" },
      { label: m.horizon.nav.science, href: "#/science" },
    ],
    society: [
      ...(playing ? [{ label: m.supply.nav.families, href: "#/families" }] : []),
      { label: m.nav.population, href: "#/society" },
      { label: m.nav.services, href: "#/services" },
      { label: m.nav.safety, href: "#/safety" },
      { label: m.nav.migration, href: "#/migration" },
      { label: m.horizon.nav.environment, href: "#/environment" },
      { label: m.immersion.nav.culture, href: "#/culture" },
      { label: m.public.nav.memory, href: "#/memory" },
    ],
    diplomacy: [
      { label: m.affairs.nav.relations, href: "#/relations" },
      { label: m.affairs.nav.negotiation, href: "#/negotiation" },
      { label: m.affairs.nav.organizations, href: "#/organizations" },
      { label: m.far.nav.summit, href: "#/summit" },
    ],
    defense: [
      { label: m.affairs.nav.forces, href: "#/forces" },
      { label: m.far.nav.war, href: "#/war" },
      { label: m.affairs.nav.conflicts, href: "#/conflicts" },
      { label: m.affairs.nav.conflict, href: "#/conflict" },
      { label: m.institutions.nav.intelligence, href: "#/intelligence" },
      { label: m.far.nav.secret, href: "#/secret" },
    ],
    business: [
      { label: m.nav.companies, href: "#/companies" },
      ...(me ? [{ label: m.horizon.nav.firm, href: "#/company" }] : []),
      { label: m.horizon.nav.market, href: "#/market" },
    ],
    statistics: [
      { label: m.votes.race.nav.reports, href: "#/reports" },
      { label: m.nav.indicator, href: "#/indicator" },
      { label: m.horizon.nav.forecasts, href: "#/forecasts" },
      ...(me ? [{ label: m.navGovernment.decisions, href: "#/decisions" }] : []),
    ],
    news: [
      { label: m.news.title, href: "#/news" },
      ...(playing
        ? [
            { label: m.public.nav.scandal, href: "#/scandal" },
            { label: m.public.nav.speech, href: "#/speech" },
          ]
        : []),
      { label: m.institutions.nav.media, href: "#/media" },
      ...(me ? [{ label: m.institutions.nav.network, href: "#/network" }] : []),
      ...(me ? [{ label: m.votes.race.nav.press, href: "#/press" }] : []),
    ],
    character: [
      { label: m.profile.title, href: "#/me" },
      ...(playing
        ? [
            { label: m.public.nav.inner, href: "#/inner" },
            { label: m.public.nav.season, href: "#/season" },
            { label: m.ways.nav.calling, href: "#/calling" },
            { label: m.regimes.nav.book, href: "#/book" },
          ]
        : []),
      { label: m.votes.race.nav.career, href: "#/career" },
      { label: m.votes.race.nav.movements, href: "#/movements" },
      ...(power.office?.level === "nation" ? [{ label: m.horizon.nav.advisers, href: "#/advisers" }] : []),
    ],
    settings: [
      { label: m.settings.title, href: "#/settings" },
      { label: m.games.title, href: "#/games" },
    ],
  });
  const sections = $derived(everything[area]);
  /** What the menu of this office leaves out. */
  const rest = $derived(
    everywhere
      .filter(({ id }) => !["desk", "people", "more", "settings"].includes(id))
      .map(({ id, label, icon }) => ({ label, icon, sections: everything[id] })),
  );
</script>

<Shell
  homeHref={playing ? "#/desk" : me ? "#/world" : "#/observer"}
  {player}
  figures={settings.choices.reading === "simple" ? figures.slice(0, 2) : figures}
  {date}
  {...game.shared
    ? {}
    : {
        speed: String(game.speedNow),
        onspeed: (speed: string) => void game.speed(Number(speed)),
        advanceLabel: m.time.advance[settings.choices.advanceBy],
        advancing: game.pulse.advancing,
        onadvance: () => void game.advance(settings.choices.advanceBy),
      }}
  {areas}
  {area}
  {sections}
  {section}
  searchHref="#/search"
>
  <!-- Every name of a law, a party or an office comes from the rules, so nothing is drawn before them. -->
  {#if power.rules && race.rules && world.rules}{#if area === "more"}<MenuView
        groups={rest}
      />{/if}{@render children()}{/if}
</Shell>
