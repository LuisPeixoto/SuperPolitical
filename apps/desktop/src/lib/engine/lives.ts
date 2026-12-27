/** What the engine says about people: family, work, what is known of them, and who goes on. The shapes are the ones of crates/sp-session/src/lives.rs. */
import type { CompanyInfo, Day, EventInfo, PersonCard, PlaceName } from "./types.ts";

interface Words {
  pt: string;
  en: string;
}
export interface WorkRules {
  professions: {
    id: string;
    sector: number;
    levels: { f: string; m: string; en: string }[];
    exam: Words;
    skill: number;
  }[];
  questions: (Words & { id: string; answers: (Words & { skill: number; points: number })[] })[];
  courses: (Words & { id: string; skill: number; months: number })[];
}
export interface Relative {
  person: PersonCard;
  kind: "partner" | "child" | "parent" | "sibling" | "ally" | "rival" | "aide";
  profession: number | null;
  leads: boolean;
  office: PlaceName | null;
  ambition: number;
}
export interface PastLife {
  person: PersonCard;
  country: PlaceName;
  /** 0 died and 1 left public life. */
  how: number;
  day: Day;
  from: Day;
  birth: Day;
  score: number;
  title: number;
  poverty: [number, number];
  hunger: [number, number];
  each: [number, number];
  richer: number;
  laws: [number, number];
  votes: [number, number];
  years: number;
  event: number;
}
export interface LifeDetails {
  person: PersonCard;
  country: number;
  coin: string;
  family: Relative[];
  close: number | null;
  single: boolean;
  energy: number | null;
  goals: { goal: number; done: number }[];
  clans: { root: PersonCard; people: PersonCard[]; count: number; weight: number }[];
  savings: number;
  waiting: boolean;
  since: Day | null;
  office: { days: number; capital: number } | null;
  past: PastLife[];
}
export interface PostInfo {
  profession: number;
  level: number;
  /** 0 the state, 1 a school, 2 a company, 3 one's own and 4 an organization of many countries. */
  employer: number;
  company: CompanyInfo | null;
  bloc: number | null;
  place: PlaceName | null;
  /** In a month. */
  pay: number;
}
export interface OpeningInfo {
  number: number;
  post: PostInfo;
  until: Day;
  chance: number;
  /** They called first. */
  invited: boolean;
}
export interface WorkDetails {
  person: PersonCard;
  coin: string;
  profession: number;
  reach: number;
  name: number;
  contacts: number;
  energy: number;
  job: { post: PostInfo; since: Day; record: number; raised: Day; raise: boolean } | null;
  past: { post: PostInfo; from: Day; to: Day; how: number }[];
  openings: OpeningInfo[];
  interview: { opening: OpeningInfo; day: Day; question: number; with: PersonCard } | null;
  exam: { profession: number; day: Day; places: number; people: number; entered: boolean } | null;
  hours: number;
  ready: number;
  course: { course: number; left: number } | null;
  courseCost: number[];
  degree: number;
  businessCost: number;
  savings: number;
  governs: boolean;
  away: Day | null;
  wage: number;
  salary: number | null;
}
export interface LegacyDetails {
  waiting: boolean;
  coin?: string;
  past: PastLife | null;
  next: (Relative & { inherits: { savings: number | null; name: number }; feeling: number; skills: number[] })[];
  life?: EventInfo[];
}
export interface KnownInfo {
  /** 0 wants, 1 close to, 2 against, 3 their party moves and 4 loyalty. */
  facts: { kind: number; about: PersonCard | null; value: number; sure: number }[];
  seen: number;
  followed: boolean;
  around: { person: PersonCard; feeling: number; why: number }[];
  feeling: number | null;
  can: boolean;
}
export interface FreeDetails {
  place: PlaceName;
  changes: number;
  undo: boolean;
  created: number;
  people: number;
  product: number;
  inflation: number;
  idle: number;
  drought: number;
  approval: number;
  forces: number;
  regime: number;
  votes: boolean;
  blocs: number[];
  head: PersonCard | null;
  leaders: { person: PersonCard; party: number }[];
  prices: number[];
  defence: number;
  conflicts: { number: number; kind: number; place: PlaceName }[];
  regions: PlaceName[];
}
export interface Foreseen {
  refused?: string;
  years: number;
  product: number;
  inflation: number;
  poverty: number;
  approval: number;
  left: number;
  food: number;
}

export type Deed =
  | { life: "apply"; opening: number }
  | { life: "answer"; choice: number }
  | { life: "quit" | "raise" | "business" | "exam" | "family" | "retire" | "watch" }
  | { life: "study"; hours: number }
  | { life: "course"; course: number }
  | { life: "meet" | "deal" | "investigate" | "goOn"; person: number }
  | { life: "follow"; person: number; on: boolean };
export type Tool =
  | { tool: "product"; country: number; percent: number }
  | { tool: "inflation" | "idle" | "approval"; country: number; value: number }
  | { tool: "water"; country: number; dry: number }
  | { tool: "forces"; country: number; people: number }
  | { tool: "regime"; country: number; regime: number }
  | { tool: "bloc"; country: number; bloc: number; joins: boolean }
  | { tool: "leader"; country: number; person: number | null }
  | { tool: "border"; region: number; country: number }
  | { tool: "person"; person: number; how: number }
  | { tool: "price"; product: number; percent: number }
  | { tool: "disaster"; country: number; kind: number }
  | { tool: "war"; one: number; other: number }
  | { tool: "peace"; conflict: number }
  | { tool: "discovery"; country: number; percent: number }
  | { tool: "law"; country: number; law: number; values: number[] }
  | { tool: "money"; country: number; millions: number }
  | { tool: "rate"; country: number; value: number }
  | { tool: "spending"; country: number; area: number; percent: number }
  | { tool: "strike"; country: number };

/** Made together: all of them, or none. */
export interface Changes {
  country: number;
  tools: Tool[];
}

interface Done {
  event?: number;
  refused?: string;
}
type Nothing = Record<string, never>;
export interface LifeQuestions {
  workRules: Nothing;
  life: Nothing;
  work: Nothing;
  legacy: Nothing;
  liveOn: Deed;
  free: { country: number };
  shape: Changes;
  undo: Nothing;
  foresee: Changes;
}
export interface LifeAnswers {
  workRules: WorkRules;
  life: LifeDetails;
  work: WorkDetails;
  legacy: LegacyDetails;
  liveOn: Done;
  free: FreeDetails;
  shape: Done;
  undo: { undone: boolean };
  foresee: Foreseen;
}
