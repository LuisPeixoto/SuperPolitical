/** What the engine says about the day of the player. The shapes are the ones of crates/sp-session/src/story.rs. */
import type { Mood } from "../ui/face.ts";
import type { Day, PersonCard, PlaceName } from "./types.ts";

export interface Said {
  pt: string;
  en: string;
}
/** Somebody in a scene. `as` is the name the lines use for them. */
export interface CastInfo {
  as: string;
  person: PersonCard;
  key: string | null;
  /** From 0 (a stranger) to 3. */
  known: number | null;
  title: Said | null;
}
export interface DayCard {
  scene: string;
  /** 0 morning, 1 afternoon, 2 evening. */
  slot: number;
  set: string;
  /** 0 waits, 1 was lived and 2 went on without the player. */
  state: number;
  pull: number;
  title: Said;
  teaser: Said;
  cast: CastInfo[];
}
export interface LineInfo {
  who: string | null;
  mood: Mood | null;
  text: Said;
}
export interface SceneInfo {
  scene: string;
  set: string;
  slot: number;
  pull: number;
  title: Said;
  cast: CastInfo[];
  lines: LineInfo[];
  /** What the player wrote until now, in what is written by hand. */
  written: Said[];
  choices: { at: number; text: Said; hint: Said | null }[];
}
export interface LivedInfo {
  scene: string;
  day: Day;
  event: number;
  set: string;
  title: Said;
  said: Said | null;
  people: PersonCard[];
}
export interface StoryInfo {
  day: Day;
  hour: number;
  /** From 0 (rested) to 100. */
  tired: number;
  peace: number;
  tension: number;
  /** Political strength, from 0 to 100, of who has an office. */
  strength: number | null;
  cards: DayCard[];
  now: SceneInfo | null;
  last: { scene: string; said: Said; reply: LineInfo[] } | null;
  lived: LivedInfo[];
  told: { day: Day; text: Said }[];
  tomorrow: { slot: number; set: string; text: Said; cast: CastInfo[] } | null;
  promises: { to: PersonCard; due: Day; made: Day; text: Said }[];
}

export type Tale =
  | { tale: "enter"; card: number }
  | { tale: "answer"; choice: number }
  | { tale: "pass" }
  | { tale: "visit"; scene: string; person: number }
  | { tale: "knock"; person: number; way: number }
  | { tale: "walk" }
  | { tale: "look"; person: number }
  | { tale: "begin"; goal: string; path: string }
  | { tale: "push"; goal: string; how: number }
  | { tale: "drop"; goal: string }
  | { tale: "confront"; person: number }
  | { tale: "plot"; target: number; through: number; with: number[] }
  | { tale: "strike"; stop: boolean }
  | { tale: "court"; how: number }
  | { tale: "live"; way: number }
  | { tale: "craft"; act: number }
  | { tale: "open"; start: number }
  | { tale: "hard"; level: number }
  | { tale: "respond"; how: number }
  | { tale: "speech"; theme: number; promise: number; enemy: number; tone: number }
  | { tale: "protect"; guard: number };

export interface StoryQuestions {
  story: Record<string, never>;
  circle: { exact?: boolean };
  bond: { id: number };
  doors: Record<string, never>;
  matters: Record<string, never>;
  street: Record<string, never>;
  plots: Record<string, never>;
  account: Record<string, never>;
  tale: Tale;
}
export interface StoryAnswers {
  story: StoryInfo | null;
  circle: CircleInfo | null;
  bond: BondDetails | null;
  doors: { rank: number; strength: number; doors: DoorInfo[] } | null;
  matters: MattersInfo | null;
  street: StreetInfo | null;
  plots: PlotsInfo | null;
  account: AccountInfo | null;
  tale: { event?: number; refused?: string };
}

/** What the player can see of somebody. What is not known is not here. */
export interface BondInfo {
  person: PersonCard;
  key: string;
  /** 0 a face, 1 how they are, 2 what they want and 3 what they hide. */
  known: number;
  title: Said | null;
  /** From 0 (would hurt the player) to 4 (would do anything for them), as it looks. */
  warmth: number;
  /** Trust between two numbers, for who knows them well. */
  band: [number, number] | null;
  respect: number | null;
  afraid: boolean;
  owed: number;
  says: WantName | null;
  wants: WantName | null;
  hides: SecretName | null;
  since: Day;
  seen: Day;
  ties: { with: number; close: number; hidden: boolean }[];
  lived: number;
}
export type WantName = "power" | "money" | "recognition" | "safety" | "revenge" | "belonging" | "justice" | "peace";
export type SecretName = "none" | "debt" | "affair" | "illness" | "spy" | "bribe" | "past";
export type GroupName = "workers" | "business" | "faith" | "youth" | "elders" | "servants" | "police" | "press";
export type TopicName = "taxes" | "strike" | "police" | "works" | "forest" | "schools" | "press" | "party";
export interface PromiseInfo {
  to: PersonCard;
  text: Said;
  made: Day;
  due: Day;
  /** 0 waits, 1 was kept and 2 was broken. */
  state: number;
}
export interface CircleInfo {
  people: BondInfo[];
  groups: { id: GroupName; mood: number; value: number | null }[];
  stances: { topic: TopicName; side: number; day: Day; turned: number }[];
  promises: PromiseInfo[];
}
export interface BondDetails extends BondInfo {
  scenes: LivedInfo[];
  promises: Omit<PromiseInfo, "to">[];
}
export interface DoorInfo {
  bond: BondInfo;
  /** 1 a town, 2 a region and 3 a country. */
  rank: number;
  place: PlaceName | null;
  ways: { way: number; hope: number }[];
  /** 0 waits, 1 was received, 2 by somebody else and 3 was refused. */
  last: { way: number; made: Day; answer: Day; state: number } | null;
}
export interface GoalInfo {
  id: string;
  title: Said;
  text: Said;
  wins: Said;
  loses: Said;
  service: number | null;
}
export interface PathInfo {
  id: string;
  title: Said;
  text: Said;
  days: number;
  strength: number;
  hope: number;
  steps: Said[];
  likes: { group: GroupName; by: number }[];
  keeper: { person: PersonCard; key: string } | null;
}
export interface MatterInfo {
  goal: GoalInfo;
  path: Said;
  steps: Said[];
  step: number;
  /** Out of a thousand. */
  done: number;
  /** Days standing still. */
  still: number;
  /** 0 goes on, 1 done, 2 given up, 3 filed and 4 done by somebody else. */
  state: number;
  since: Day;
  ended: Day | null;
  keeper: PersonCard;
  owes: boolean;
}
export interface MattersInfo {
  strength: number;
  hour: number;
  openings: { goal: GoalInfo; until: Day; paths: PathInfo[] }[];
  matters: MatterInfo[];
}
export type Passerby = Omit<PersonCard, "alive" | "you">;
export type VoiceInfo = { who: Passerby; turn: number } & (
  | { about: "service"; which: number }
  | { about: "you"; mood: number }
  | { about: "broke" | "kept" | "done"; text: Said }
  | { about: "price" | "life" }
);
export interface StreetInfo {
  voices: VoiceInfo[];
  known: { bond: BondInfo }[];
  town: PlaceName;
  content: number;
  hour: number;
}

/** What is known of what others are after, and what the player is after with them. */
export interface PlotsInfo {
  plans: {
    who: BondInfo | null;
    clue: number;
    /** 0 goes on, 1 worked and 2 was stopped. */
    state: number;
    since: Day;
    aim: number | null;
    step: number | null;
  }[];
  /** Deals, threats and honesty: what the others learned about the player. */
  habits: number[];
  plot: {
    target: BondInfo | null;
    through: number;
    ready: number;
    since: Day;
    odds: number;
    heard: number;
    partners: { who: BondInfo | null; help: number }[];
  } | null;
  past: { target: BondInfo | null; state: number; since: Day }[];
  people: { bond: BondInfo; help: [number, number][] }[];
  party: { mine: number; boss: number; rival: number; convention: Day; runs: boolean };
}
export interface AccountInfo {
  chains: LivedInfo[][];
  lines: { line: string; day: Day }[];
}
