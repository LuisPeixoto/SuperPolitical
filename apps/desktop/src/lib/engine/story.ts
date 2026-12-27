/** What the engine says about the day of the player. The shapes are the ones of crates/sp-session/src/story.rs. */
import type { Mood } from "../ui/face.ts";
import type { Day, PersonCard } from "./types.ts";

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

export type Tale = { tale: "enter"; card: number } | { tale: "answer"; choice: number } | { tale: "pass" };

export interface StoryQuestions {
  story: Record<string, never>;
  tale: Tale;
}
export interface StoryAnswers {
  story: StoryInfo | null;
  tale: { event?: number; refused?: string };
}
