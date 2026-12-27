import type { Character, Day, PersonCard, PlaceName } from "./types.ts";

export interface PastDay {
  id: string;
  start: Day;
  pt: string;
  en: string;
  notePt: string;
  noteEn: string;
}

export type Change =
  | { change: "product"; country: string; percent: number }
  | { change: "inflation" | "idle" | "approval"; country: string; value: number }
  | { change: "forces"; country: string; people: number }
  | { change: "regime"; country: string; regime: number }
  | { change: "bloc"; country: string; bloc: number; joins: boolean }
  | { change: "border"; region: string; country: string }
  | { change: "war"; one: string; other: string }
  | { change: "trust"; one: string; other: string; value: number }
  | { change: "law"; country: string; law: number; values: number[] }
  | { change: "price"; product: number; percent: number }
  | { change: "head"; country: string; given: string; family: string; female: boolean; age: number }
  | { change: "party"; country: string; at: number; liked: number };

export const goalKinds = [
  "inflation",
  "idle",
  "approval",
  "growth",
  "poverty",
  "peace",
  "bloc",
  "warming",
  "votes",
] as const;
export interface Goal {
  kind: (typeof goalKinds)[number];
  country?: string | null;
  bloc?: number | null;
  value?: number;
  below?: boolean;
  years: number;
  main?: boolean;
}
export interface Scenario {
  format: 1;
  name: string;
  story: string;
  author: string;
  seed: string;
  start: string;
  base: string;
  changes: Change[];
  goals: Goal[];
  /** Scenes for the life of who plays, as data. The editor keeps them as they came. */
  scenes?: unknown[];
}
export interface ScenarioRow {
  id: string;
  name: string;
  story?: string;
  author?: string;
  start?: Day | null;
  base?: string;
  goals?: number;
  changes?: number;
  scenes?: number;
  /** Its scenes enter every new life. */
  on?: boolean;
  problem?: string;
}
export interface Quest {
  name: string;
  story: string;
  aims: {
    kind: number;
    country: PlaceName | null;
    bloc: number;
    value: number;
    below: boolean;
    years: number;
    main: boolean;
    months: number;
    done: Day | null;
    now: number | null;
    holds: boolean;
  }[];
}
export interface ScenarioCheck {
  problems: { what: string; change: number | null; goal: number | null }[];
  /** What is wrong with its scenes. */
  scenes?: string[];
  faults: string[];
  empty?: number;
  mayors?: number;
  leaderless?: number;
  quest?: Quest | null;
  /** Who is in each organization, with the changes. */
  blocs?: { number: number; members: string[] }[];
  /** Of the country that was asked about. */
  parties?: { kind: number; liked: number }[];
  head?: PersonCard | null;
}
export interface Trial {
  running: boolean;
  done?: number;
  answer: { faults: string[]; counts: number[]; quest: Quest | null; day: Day } | null;
}

/** What the shell knows about shared worlds. */
export interface Worlds {
  now: string | null;
  all: { address: string; world: string; name: string }[];
  hosting: { address: string; port: number; near: boolean; game: string; here: string[] } | null;
}
export interface Hello {
  address: string;
  world: string;
  day: Day;
  people: number;
  most: number;
  contract: number;
}
export interface Member {
  member: number;
  name: string;
  here: boolean;
  away: boolean;
  muted: boolean;
  person: PersonCard | null;
  office: string | null;
  place: { name: string; namePt: string } | null;
  country: number | null;
  governs: number | null;
  role: number;
  key: string;
}
export interface Room {
  world: string;
  day: Day;
  me: number;
  host: boolean;
  people: Member[];
  most: number;
  paused: boolean;
  pace: number;
  /** Seconds of our time for each day, from the slowest. */
  paces: number[];
  votes: number[];
  mine: number | null;
  here: number;
  lines: { number: number; seat: number; day: Day; text: string }[];
  notes: { number: number; from: number; to: number; day: Day; sealed: string }[];
  shelf: {
    number: number;
    by: number;
    name: string;
    story: string;
    scenes: number;
    likes: number;
    liked: boolean;
    reported: boolean;
    hidden: boolean;
    reports: number;
  }[];
  offers: { number: number; from: number; to: number; treaty: number; text: string; until: Day }[];
}
export type Wish =
  | { table: "worlds" | "leave" | "room" | "close" }
  | { table: "hello" | "enter" | "forget"; address: string }
  | { table: "join"; address: string; code: string; name: string; character: Character; role: number }
  | { table: "shelf"; number: number }
  | {
      table: "do";
      deed:
        | { do: "say"; text: string }
        | { do: "pace"; pace: number }
        | { do: "propose"; to: number; treaty: number; text: string }
        | { do: "answer"; number: number; yes: boolean }
        | { do: "role"; role: number }
        | { do: "key"; key: string }
        | { do: "whisper"; to: number; sealed: string }
        | { do: "show"; text: string }
        | { do: "like"; number: number; on: boolean }
        | { do: "report"; number: number };
    }
  | {
      table: "order";
      order:
        | { do: "mute" | "ban"; member: number; on: boolean }
        | { do: "erase"; line: number }
        | { do: "pause"; on: boolean }
        | { do: "shelf"; number: number; stays: boolean }
        | { do: "copy" };
    }
  | { table: "host"; name: string; code: string; most: number; me: string; near: boolean };

type Nothing = Record<string, never>;
export interface ExpansionQuestions {
  pastDays: Nothing;
  scenarios: Nothing;
  scenario: { id: string };
  checkScenario: { text: string; country?: number | null };
  saveScenario: { text: string; id?: string | null };
  deleteScenario: { id: string };
  tryScenario: { text: string };
  trial: Nothing;
  stopTrial: Nothing;
  quest: Nothing;
}
export interface ExpansionAnswers {
  pastDays: PastDay[];
  scenarios: { folder: string; all: ScenarioRow[] };
  scenario: Scenario;
  checkScenario: ScenarioCheck;
  saveScenario: { id: string; path: string };
  deleteScenario: null;
  tryScenario: { problems: ScenarioCheck["problems"] };
  trial: Trial;
  stopTrial: Trial;
  quest: Quest | null;
}
