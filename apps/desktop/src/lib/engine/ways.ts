/** What the engine says about a way to live, about coming back to a game and about the challenge of the week. */
import type { LivedInfo } from "./story.ts";
import type { Both } from "./far.ts";
import type { Day, PersonCard } from "./types.ts";

export interface CallingInfo {
  hard: number;
  /** Whether there is a part of the day left to spend. */
  free: boolean;
  now: { way: number; since: Day; name: number; danger: number; rank: number; ready: number[]; locked: number } | null;
  ways: {
    id: string;
    name: Both;
    arm: Both;
    peril: Both;
    ranks: Both[];
    acts: { name: Both; hint: Both; every: number; up: number; danger: number }[];
  }[];
}
export interface BackInfo {
  today: Day;
  last: LivedInfo | null;
  open: boolean;
  owed: { text: Both; due: Day; to: PersonCard }[];
  people: { who: PersonCard; title: Both | null; key: string; warm: number }[];
  /** What this life has reached so far. A free world reaches nothing. */
  medals: string[];
  steps: { scene: boolean; matter: boolean; begin: boolean; calling: boolean };
}
export interface WeekInfo {
  week: string;
  seed: string;
  id: string;
  name: Both;
  story: Both;
  country: number | null;
  office: string;
  opening: number | null;
  until: Day;
}
export interface WayQuestions {
  calling: Record<string, never>;
  back: Record<string, never>;
  week: Record<string, never>;
  turnScenes: { id: string; on: boolean };
}
export interface WayAnswers {
  calling: CallingInfo | null;
  back: BackInfo | null;
  week: WeekInfo;
  turnScenes: null;
}
