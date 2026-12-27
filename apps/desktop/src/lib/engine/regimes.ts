/** What the engine says about the rules of a country and about the book of a life. The shapes are the ones of crates/sp-session/src/regimes.rs. */
import type { LivedInfo } from "./story.ts";
import type { Day, PersonCard, PlaceName } from "./types.ts";

export type FormName =
  "presidential" | "mixed" | "parliamentary" | "crown" | "absolute" | "party" | "junta" | "faith" | "councils";
export type ArticleName =
  | "head"
  | "term"
  | "again"
  | "parliament"
  | "courts"
  | "press"
  | "federation"
  | "army"
  | "faith"
  | "vote"
  | "parties"
  | "property";
export type PillarName = "barracks" | "party" | "money" | "press" | "courts" | "street" | "abroad";
export interface CharterInfo {
  form: FormName;
  votes: boolean;
  since: Day;
  articles: { id: ArticleName; texts: number; now: number }[];
  pillars: { id: PillarName; holds: number }[];
  ways: { way: number; hope: number }[];
  change: { way: number; articles: [number, number][]; since: Day; due: Day; known: number; hope: number } | null;
  crown: { heir: number; love: number; since: Day } | null;
  silenced: number;
  resistance: number;
  heir: boolean;
  leaving: { region: PlaceName; wish: number; state: number }[];
  /** Whether the player has an office in this country, and whether they govern it. */
  mine: boolean;
  head: boolean;
}
export type RegimeOrder =
  | { regime: "change"; way: number; articles: [number, number][] }
  | { regime: "desist" }
  | { regime: "pillar"; pillar: number }
  | { regime: "rule"; how: number }
  | { regime: "region"; region: number; how: number }
  | { regime: "crown"; how: number };

export type EndingName =
  | "tyrant"
  | "crown"
  | "prison"
  | "exile"
  | "fallen"
  | "feared"
  | "statesman"
  | "ruler"
  | "builder"
  | "word"
  | "climbing"
  | "peace"
  | "forgotten";
export interface BiographyInfo {
  who: PersonCard;
  since: Day;
  today: Day;
  chapters: { year: number; many: number; scenes: LivedInfo[] }[];
  /** Promises that were kept and broken. */
  promises: [number, number];
  done: number;
  lost: number;
  crossed: string[];
  friend: PersonCard | null;
  enemy: PersonCard | null;
  scandals: number[];
  ending: EndingName;
  office: { office: string; place: PlaceName } | null;
}
export interface RegimeQuestions {
  charter: { country: number };
  rule: RegimeOrder;
  biography: Record<string, never>;
}
export interface RegimeAnswers {
  charter: CharterInfo | null;
  rule: { event?: number; refused?: string };
  biography: BiographyInfo | null;
}
