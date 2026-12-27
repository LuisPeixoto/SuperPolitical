/** What the engine says about a war, about the planet and about what belongs to one country only. The shapes are the ones of crates/sp-session/src/far.rs. */
import type { Day, PersonCard, PlaceName } from "./types.ts";

export type AimName = "defend" | "land" | "remove" | "honour" | "distract";
export type TemperName = "bold" | "careful" | "political" | "disloyal";
export type GoodName = "fuel" | "shells" | "food" | "roads";
export type Both = { pt: string; en: string };
export interface GeneralInfo {
  who: Pick<PersonCard, "id" | "name" | "female" | "age" | "looks">;
  temper: TemperName;
  /** From 0 to 3. */
  skill: number;
  trust: number;
}
export interface RoomInfo {
  conflict: number;
  kind: number;
  enemy: PlaceName | null;
  since: Day;
  days: number;
  aim: AimName;
  told: boolean;
  general: GeneralInfo;
  bench: GeneralInfo[];
  goods: { id: GoodName; left: number }[];
  /** What was written, which is not always what happened. */
  reports: { day: Day; region: string | null; says: number; dead: number }[];
  asked: Day | null;
  crimes: number;
  support: number;
  dead: number;
  cost: number;
  talks: number;
  allies: PlaceName[];
  truce: Day | null;
  fronts: (string | null)[];
  past: number[];
}
export interface WarInfo {
  rooms: RoomInfo[];
  head: boolean;
  ration: number;
  ladder: number;
  warheads: number;
  after: { veterans: number; care: number; hate: number; unjudged: boolean } | null;
  alarm: { day: Day; other: PlaceName } | null;
  forces: { active: number; reserve: number; called: number; ready: number } | null;
  worth: number;
}
export type WarOrder =
  | { warroom: "aim"; aim: number; told: boolean }
  | { warroom: "general"; which: number }
  | { warroom: "send"; good: number }
  | { warroom: "front"; how: number }
  | { warroom: "ally"; which: number }
  | { warroom: "truth" }
  | { warroom: "ration"; level: number }
  | { warroom: "ladder"; up: boolean }
  | { warroom: "alarm"; answer: number }
  | { warroom: "after"; how: number };

export type MoneyName = "dollar" | "euro" | "yuan" | "others" | "gold";
export type ToolName = "machines" | "drones" | "faces" | "years";
export type SecretName = "colonel" | "dark" | "rebels" | "radio" | "accounts";
export interface PlanetInfo {
  head: boolean;
  /** Thousandths of a degree above the time before factories. */
  warming: number;
  harvest: { country: PlaceName; loses: number }[];
  signs: {
    swan: number;
    place: PlaceName;
    since: Day;
    state: number;
    looked: boolean;
    ready: boolean;
    title: Both;
    text: Both;
    real: boolean | null;
    due: Day | null;
  }[];
  projects: Both[];
  works: { country: PlaceName; project: number; done: number; since: Day; mine: boolean }[];
  order: { country: PlaceName; weight: number; before: number }[];
  moneys: { id: MoneyName; share: number }[];
  tools: { id: ToolName; share: number }[];
  chains: { port: PlaceName; hurt: PlaceName; days: number; open: boolean; mine: boolean }[];
  themes: Both[];
  summit: {
    theme: number;
    round: number;
    state: number;
    since: Day;
    clauses: { text: Both; closed: boolean; hope: number }[];
    guests: { country: PlaceName; who: PersonCard | null; mood: number; wants: number }[];
  } | null;
  own: {
    id: string;
    title: Both;
    sub: Both;
    gauges: { name: Both; now: number; low: Both | null }[];
    acts: { name: Both; hint: Both; price: number; gauges: number[]; ready: boolean }[];
  } | null;
  secrets: { id: SecretName; works: number; found: number; price: number }[];
  going: { target: PlaceName; kind: number; since: Day; due: Day; state: number; strong: boolean }[];
}
export type PlanetOrder =
  | { planet: "look"; swan: number }
  | { planet: "ready"; swan: number }
  | { planet: "project"; project: number }
  | { planet: "push" }
  | { planet: "chain"; how: number }
  | { planet: "own"; act: number }
  | { planet: "summit"; theme: number }
  | { planet: "speak"; how: number; about: number }
  | { planet: "leave" }
  | { planet: "secret"; target: number; kind: number }
  | { planet: "stop" };
type Done = { event?: number; refused?: string };
export interface FarQuestions {
  warroom: { country: number };
  command: WarOrder;
  planet: { country: number };
  decideFar: PlanetOrder;
}
export interface FarAnswers {
  warroom: WarInfo | null;
  command: Done;
  planet: PlanetInfo | null;
  decideFar: Done;
}
