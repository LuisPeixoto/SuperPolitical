import type { Backend } from "../backend.ts";
import type { Step } from "../engine/types.ts";
import { i18n, languages, type Language } from "../i18n/index.svelte.ts";
import { chances } from "../world/likely.svelte.ts";
import type { PaletteName } from "../tokens.ts";

export interface Choices {
  language: Language;
  palette: PaletteName;
  /** In percent of the size drawn in the design system. */
  textSize: number;
  reduceMotion: boolean;
  music: boolean;
  /** The window over the whole screen. The shell reads it before the first drawing. */
  fullscreen: boolean;
  /** The lines of a scene said out loud by the voice of the system. */
  voice: boolean;
  /** Every chance as a number, and not in words. */
  exact: boolean;
  /** How much is on the screen at once. */
  reading: ReadingName;
  /** The street, the plenary and the barracks are heard. */
  places: boolean;
  /** What was reached in any game of this computer. */
  medals: string[];
  /** What the main button of the header advances. */
  advanceBy: Step;
  /** When time stops by itself. */
  stops: Record<StopName, boolean>;
  /** Stop only with what happens in the country of the player. */
  stopsHere: boolean;
  /** Who writes what advisers say: the texts of the game, or a model that runs on this computer. */
  writer: WriterName;
  writerAddress: string;
  writerModel: string;
}
export type ReadingName = "simple" | "normal" | "full";
export const readings: readonly ReadingName[] = ["simple", "normal", "full"];
export type WriterName = "none" | "local";
export type StopName = "elections" | "leaders" | "deaths" | "crises" | "mine" | "scenes";

export const palettes: readonly PaletteName[] = ["standard", "safe", "contrast"];
export const textSizes = { min: 90, max: 130, step: 5 } as const;
export const steps: readonly Step[] = ["day", "week", "month", "year"];
export const stopNames: readonly StopName[] = ["elections", "leaders", "deaths", "crises", "mine", "scenes"];
export const defaults: Choices = {
  language: "pt-BR",
  palette: "standard",
  textSize: 100,
  reduceMotion: false,
  music: true,
  fullscreen: true,
  voice: false,
  exact: false,
  reading: "normal",
  places: true,
  medals: [],
  advanceBy: "day",
  stops: { elections: false, leaders: false, deaths: false, crises: false, mine: true, scenes: true },
  stopsHere: true,
  writer: "none",
  writerAddress: "127.0.0.1:11434",
  writerModel: "",
};

/** Reads what was saved, keeping only values that still make sense. An old or edited file never breaks the game. */
export function parse(text: string | null): Choices {
  const saved: Partial<Record<keyof Choices, unknown>> = text ? JSON.parse(text) : {};
  const choice = <T>(value: unknown, allowed: readonly T[], fallback: T) =>
    allowed.includes(value as T) ? (value as T) : fallback;
  const stops = (typeof saved.stops === "object" && saved.stops ? saved.stops : {}) as Partial<
    Record<StopName, unknown>
  >;
  const line = (value: unknown, fallback: string) => (typeof value === "string" ? value.slice(0, 120) : fallback);
  const size =
    typeof saved.textSize === "number" && Number.isFinite(saved.textSize) ? saved.textSize : defaults.textSize;
  return {
    language: choice(saved.language, languages, defaults.language),
    palette: choice(saved.palette, palettes, defaults.palette),
    textSize: Math.min(textSizes.max, Math.max(textSizes.min, Math.round(size / textSizes.step) * textSizes.step)),
    reduceMotion: saved.reduceMotion === true,
    music: saved.music !== false,
    fullscreen: saved.fullscreen !== false,
    voice: saved.voice === true,
    exact: saved.exact === true,
    reading: choice(saved.reading, readings, defaults.reading),
    places: saved.places !== false,
    medals: Array.isArray(saved.medals)
      ? [...new Set(saved.medals.filter((one): one is string => typeof one === "string" && one.length < 20))].slice(
          0,
          60,
        )
      : [],
    advanceBy: choice(saved.advanceBy, steps, defaults.advanceBy),
    stops: Object.fromEntries(
      stopNames.map((name) => [name, typeof stops[name] === "boolean" ? stops[name] : defaults.stops[name]]),
    ) as Choices["stops"],
    stopsHere: saved.stopsHere !== false,
    writer: saved.writer === "local" ? "local" : "none",
    writerAddress: line(saved.writerAddress, defaults.writerAddress),
    writerModel: line(saved.writerModel, defaults.writerModel),
  };
}

export class Settings {
  choices = $state<Choices>({ ...defaults });
  problem = $state<"load" | "save" | null>(null);
  #pending: Promise<void> = Promise.resolve();

  constructor(private readonly backend: Backend) {}

  async load(): Promise<void> {
    try {
      this.choices = parse(await this.backend.loadSettings());
    } catch (error) {
      console.error("settings", error);
      this.problem = "load";
    }
    this.apply();
  }

  change(changes: Partial<Choices>): Promise<void> {
    this.choices = { ...this.choices, ...changes };
    this.apply();
    const text = JSON.stringify(this.choices);
    // One save at a time and in order, so the last choice is the one that stays.
    this.#pending = this.#pending.then(async () => {
      try {
        await this.backend.saveSettings(text);
        this.problem = null;
      } catch (error) {
        console.error("settings", error);
        this.problem = "save";
      }
    });
    return this.#pending;
  }

  /** The change is kept only when the system accepts it. */
  async fullscreen(on: boolean): Promise<boolean> {
    try {
      await this.backend.fullscreen(on);
    } catch (error) {
      console.warn("fullscreen", error);
      return false;
    }
    await this.change({ fullscreen: on });
    return true;
  }

  private apply(): void {
    i18n.language = this.choices.language;
    chances.exact = this.choices.exact || this.choices.reading === "full";
    chances.voice = this.choices.voice;
    if (typeof document === "undefined") return;
    const root = document.documentElement;
    root.lang = this.choices.language;
    root.dataset.reading = this.choices.reading;
    root.dataset.palette = this.choices.palette;
    root.dataset.motion = this.choices.reduceMotion ? "reduced" : "full";
    root.style.setProperty(
      "--text-scale",
      String((this.choices.textSize / 100) * (this.choices.reading === "simple" ? 1.12 : 1)),
    );
  }
}
