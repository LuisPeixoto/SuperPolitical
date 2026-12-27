import { ask, askNumbers, present, watch } from "../engine/client.ts";
import type { Answers, PlaceId, PlaceName, Pulse, Questions, Step, Stops, WorldInfo } from "../engine/types.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { Format } from "../i18n/format.ts";
import { readPlaces, type Places } from "../map/places.ts";
import { readShapes, type Shapes } from "../map/shapes.ts";

/** The game that is open, for every screen. It only repeats what the engine says. */
class Game {
  info = $state.raw<WorldInfo | null>(null);
  pulse = $state.raw<Pulse>({});
  /** Why the engine could not start, if it could not. */
  problem = $state<string | null>(null);
  /** The place in the panel of the map, kept while the player goes from one screen to another. */
  selected = $state<PlaceId | null>(null);
  /** The country in the screen of the country. */
  country = $state<number | null>(null);
  /** Where the player lives. */
  home = $state<number | null>(null);
  region = $state<number | null>(null);
  town = $state<number | null>(null);

  // Each part of the pulse by itself: a screen that uses one does not start again when another changes.
  readonly day = $derived(this.pulse.day);
  readonly id = $derived(this.pulse.id);
  readonly open = $derived(this.pulse.id !== undefined);
  /** The number of the latest event about a country. */
  readonly latest = $derived(this.pulse.news?.[0]);
  readonly saved = $derived(this.pulse.saved);
  /** The day of the history that is open, if there is one. */
  readonly past = $derived(this.pulse.past ?? null);
  readonly shared = $derived(this.pulse.shared ?? null);
  readonly speedNow = $derived(this.pulse.speed ?? 0);
  readonly stoppedBy = $derived(this.pulse.stoppedBy ?? null);
  readonly saveProblem = $derived(this.pulse.problem ?? "");
  /** The month of the simulation, for what only changes from one month to the next. */
  readonly month = $derived(this.day === undefined ? undefined : new Date(this.day * 864e5).toISOString().slice(0, 7));

  #shapes?: Promise<Shapes>;
  #places?: Promise<Places>;

  async start(): Promise<boolean> {
    if (!(await present())) return false;
    this.info = await ask("data", {});
    this.pulse = (await ask("pulse", {})) ?? {};
    watch((pulse) => (this.pulse = pulse ?? {}));
    return true;
  }

  shapes(): Promise<Shapes> {
    return (this.#shapes ??= askNumbers("map").then(readShapes));
  }

  places(): Promise<Places> {
    return (this.#places ??= askNumbers("places").then(readPlaces));
  }

  /** Asks and uses the answer as the new pulse, so the screen does not wait for the next one. */
  async act<Name extends "create" | "open" | "save" | "clock">(
    name: Name,
    question: Questions[Name],
  ): Promise<Answers[Name]> {
    const pulse = await ask(name, question);
    this.pulse = pulse as Pulse;
    return pulse;
  }

  speed(speed: number): Promise<Pulse> {
    return this.act("clock", { speed });
  }

  advance(advance: Step | "decade"): Promise<Pulse> {
    return this.act("clock", { advance });
  }

  stops(stops: Stops): Promise<Pulse> {
    return this.act("clock", { stops });
  }

  async close(): Promise<void> {
    await ask("close", {});
    this.forget();
  }

  /** Nothing of the last world is left: the next pulse says which one it is now. */
  forget(): void {
    this.pulse = {};
    [this.selected, this.country, this.region, this.town, this.home] = [null, null, null, null, null];
  }

  /** The name of a place in the language of the player. Only countries have more than one. */
  name(place: Pick<PlaceName, "name" | "namePt">): string {
    return i18n.language === "pt-BR" ? (place.namePt ?? place.name) : place.name;
  }

  /** The country the screens of the economy and of the society are about: the last one seen, the one of the player, or a large one. */
  get subject(): number {
    const large = i18n.language === "pt-BR" ? "BR" : "US";
    return this.country ?? this.home ?? this.info?.countries.findIndex((country) => country.code === large) ?? 0;
  }

  countryName(id: number): string {
    const country = this.info?.countries[id];
    return country ? this.name(country) : "";
  }

  countryOf(region: number): number {
    return this.info?.regions[region]?.[1] ?? 0;
  }
}

export const game = new Game();
export const asDate = (day: number): Date => new Date(day * 864e5);
/** The way to write numbers and dates in the language of the player. */
export const format = (): Format => new Format(i18n.language);
