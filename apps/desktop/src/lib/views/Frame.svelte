<script lang="ts">
  import type { Snippet } from "svelte";
  import { ask } from "../engine/client.ts";
  import type { Answers, SummaryName } from "../engine/types.ts";
  import { i18n } from "../i18n/index.svelte.ts";
  import Shell from "../shell/Shell.svelte";
  import type { HeaderFigure, Section } from "../shell/types.ts";
  import { asDate, format, game } from "../stores/game.svelte.ts";
  import type { Settings } from "../stores/settings.svelte.ts";
  import { portrait, profession, summary } from "../world/text.ts";

  /** The frame of every screen of an open game: who plays, how the world is, the clock and where to go. */
  let {
    settings,
    area,
    section,
    children,
  }: { settings: Settings; area: "world" | "news" | "character" | "settings"; section: string; children: Snippet } =
    $props();

  const m = $derived(i18n.m);
  let me = $state.raw<Answers["person"] | null>(null);
  let numbers = $state.raw<Answers["summary"] | null>(null);
  const country = $derived(me?.country.id ?? null);

  $effect(() => {
    void game.month;
    if (!game.open) return;
    void (async () => {
      me = await ask("person", { id: null }).catch(() => null);
      numbers = await ask("summary", { country: me?.country.id ?? null }).catch(() => null);
    })();
  });

  const names: readonly SummaryName[] = ["people", "births", "deaths", "children", "old"];
  const figures = $derived<HeaderFigure[]>(
    numbers
      ? names.map((name) => {
          const { value, change, trend } = numbers![name];
          return {
            label: m.summary[name],
            value: summary(name, value),
            change: change === null ? undefined : `${format().signed(change)}${name === "people" ? "%" : ""}`,
            tone:
              name === "deaths" ? "critical" : name === "old" ? "warning" : name === "people" ? "party-1" : "positive",
            trend: trend.length > 1 ? trend : [value, value],
            essential: name === "people" || name === "births" || name === "deaths",
          };
        })
      : [],
  );
  const day = $derived(game.day === undefined ? null : asDate(game.day));
  const date = $derived(day ? { day: format().date(day), time: format().weekday(day) } : undefined);
  const player = $derived(
    me
      ? { person: portrait(me), name: me.name, role: me.alive ? profession(me, me.traits) : m.modes.observer }
      : undefined,
  );

  const areas = $derived([
    { id: "world", label: m.areas.world, icon: "world", href: "#/world" },
    { id: "news", label: m.areas.news, icon: "news", href: "#/news" },
    ...(me ? [{ id: "character", label: m.areas.character, icon: "character", href: "#/me" }] : []),
    { id: "settings", label: m.areas.settings, icon: "settings", href: "#/settings" },
  ]);
  const chosen = $derived(game.country ?? country ?? 0);
  const sections = $derived<Section[]>(
    {
      world: [
        { label: m.world.planet, href: "#/world" },
        { label: game.countryName(chosen), href: `#/country/${chosen}` },
        ...(game.town === null ? [] : [{ label: m.world.city, href: `#/city/${game.town}` }]),
        { label: m.world.history, href: "#/history" },
      ],
      news: [{ label: m.news.title, href: "#/news" }],
      character: [{ label: m.profile.title, href: "#/me" }],
      settings: [
        { label: m.settings.title, href: "#/settings" },
        { label: m.games.title, href: "#/games" },
      ],
    }[area],
  );
</script>

<Shell
  homeHref={me ? "#/world" : "#/observer"}
  {player}
  {figures}
  {date}
  speed={String(game.speedNow)}
  onspeed={(speed) => void game.speed(Number(speed))}
  advanceLabel={m.time.advance[settings.choices.advanceBy]}
  advancing={game.pulse.advancing}
  onadvance={() => void game.advance(settings.choices.advanceBy)}
  {areas}
  {area}
  {sections}
  {section}
  searchHref="#/search"
>
  {@render children()}
</Shell>
