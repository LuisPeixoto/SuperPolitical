/** What the engine says about governments. The shapes are the ones of crates/sp-session/src/government.rs. */
import type { CompanyInfo, Day, EventInfo, PersonCard, PlaceKind, PlaceName } from "./types.ts";

/** Texts that come with the rules, in the two languages. A law is a line of a file, so its name comes with it. */
export interface Texts {
  pt: string;
  en: string;
}
export type LevelName = "nation" | "region" | "town";

export interface LawParameter {
  id: string;
  unit: string;
  /** In thousandths of the unit. */
  least: number;
  most: number;
  step: number;
  start: number;
  name: Texts;
}
export interface LawRule {
  number: number;
  id: string;
  area: number;
  level: LevelName;
  kinds: number[];
  delay: number;
  risk: number;
  name: Texts;
  parameters: LawParameter[];
}
export interface LawKind {
  number: number;
  id: string;
  majority: number;
  houses: number;
  by: string[];
  days: number;
  sanction: boolean;
  name: Texts;
  note: Texts;
}
export interface CrisisOption {
  id: string;
  power: string;
  /** Percent of the production of a year. */
  cost: number;
  chance: number;
  mood: number;
  trust: number;
  name: Texts;
  note: Texts;
}
export interface RulesInfo {
  stages: string[];
  offices: { id: string; level: LevelName; least: number; elected: boolean; name: Texts; powers: string[] }[];
  areas: { id: string; name: Texts }[];
  kinds: LawKind[];
  laws: LawRule[];
  bodies: { number: number; id: string; area: number; share: number; goals: string[]; trade: number; name: Texts }[];
  works: {
    number: number;
    id: string;
    service: number;
    level: LevelName;
    months: number;
    points: number;
    name: Texts;
  }[];
  workStages: { id: string; name: Texts }[];
  crises: { number: number; id: string; days: number; ignore: number; name: Texts; options: CrisisOption[] }[];
  asks: { number: number; id: string; service: number; name: Texts; note: Texts; yes: Texts; no: Texts }[];
  currents: { id: string; name: Texts }[];
  parties: { number: number; current: string; name: Texts; short: Texts }[];
  contracts: string[];
  talks: string[];
}

export interface PartyInfo {
  at: number;
  kind: number;
  seats: [number, number];
  economy: number;
  customs: number;
  founded: number;
  members: number;
  funds: number;
  liked: number;
  bond: number;
  inside: boolean;
  head: boolean;
  leader: PersonCard | null;
  /** Year and seats of each election, the newest first. */
  past: [number, number][];
}
export interface MinistryInfo {
  body: number;
  minister: PersonCard;
  /** What the minister feels for who governs, and what they remember the most. */
  feeling: number | null;
  why: { why: number; event: number; weight: number } | null;
  party: number | null;
  skill: number;
  loyalty: number;
  record: number;
  power: number;
  since: Day;
  money: number;
  staff: number;
  profession: number;
  beliefs: number[];
}
export interface TallyInfo {
  yes: number;
  open: number;
  no: number;
}
export interface BillInfo {
  number: number;
  law: number;
  kind: number;
  stage: number;
  house: number;
  since: Day;
  due: Day;
  author: PersonCard;
  party: number | null;
  values: number[];
  before: number[];
  amended: boolean;
  count: TallyInfo;
  needed: number;
  likely: number;
  area: number;
  tallies: [TallyInfo, TallyInfo];
}
export interface CrisisInfo {
  kind: number;
  event: number;
  since: Day;
  due: Day;
  /** Production of a year, to turn percents into money. */
  year: number;
}
export interface GovernmentDetails {
  place: PlaceName;
  head: { person: PersonCard; since: Day; terms: number } | null;
  mine: boolean;
  approval: number;
  governability: number;
  cohesion: number;
  inside: [number, number];
  members: [number, number];
  legislature: number;
  yearDone: number;
  trust: number;
  divided: number;
  parties: PartyInfo[];
  /** What was said behind closed doors and reached the press, in the government of the player. */
  leak: { day: Day; event: number } | null;
  ministries: MinistryInfo[];
  bills: BillInfo[];
  laws: {
    law: number;
    kind: number;
    values: number[];
    before: number[];
    felt: number;
    since: Day;
    until: Day | null;
    party: number | null;
  }[];
  crisis: CrisisInfo | null;
  works: number;
  areas: number[];
  services: number[];
}
export interface EffectInfo {
  lever: string;
  /** Percent, or percentage points for what is a share. */
  amount: number;
}
export interface BillDetails extends BillInfo {
  rows: {
    at: number;
    kind: number;
    seats: number;
    count: TallyInfo;
    bond: number;
    inside: boolean;
    offer: number;
    /** Points of belief, side, streets and what was promised. */
    why: [number, number, number, number];
    leader: PersonCard | null;
  }[];
  place: PlaceName;
  members: number;
  cost: number;
  effects: EffectInfo[];
  mood: number;
}
export interface PreviewDetails {
  before: number[];
  values: number[];
  votes: { count: TallyInfo; needed: number; members: number }[];
  days: number;
  cost: number;
  effects: EffectInfo[];
  with: number[];
  without: number[];
  groups: { group: number; mood: number; people: number }[];
  margin: number;
  risk: number;
  delay: number;
}
export interface WorkInfo {
  number: number;
  kind: number;
  town: PlaceName;
  level: number;
  stage: number;
  done: number;
  cost: number;
  extra: number;
  paid: number;
  late: number;
  trouble: number;
  since: Day;
  opens: Day;
  served: number;
  company: CompanyInfo | null;
  at: [number, number];
}
export interface WorksDetails {
  place: PlaceName;
  works: WorkInfo[];
  opened: { kind: number; town: PlaceName; since: Day; condition: number; at: [number, number] }[];
  openedThisYear: number;
  worn: number;
  invested: number;
  budget: number;
  jobs: number;
}
export interface OfficeDetails {
  office: string;
  place: PlaceName;
  country: number;
  level: LevelName;
  governs: boolean;
  since: Day;
  capital: number;
  fame: number;
  party: number | null;
  approval: number;
  powers: string[];
  council: { members: number; inside: number; parties: PartyInfo[] } | null;
  bills: BillInfo[];
  team: MinistryInfo[];
  asks: { number: number; kind: number; since: Day; due: Day }[];
  shortlist: {
    body: number;
    person: PersonCard;
    party: number | null;
    skill: number;
    honesty: number;
    loyalty: number;
    profession: number;
    beliefs: number[];
  }[];
  talks: { region: number; topic: number; since: Day; state: number }[];
  found: { contract: number; strange: number; day: Day }[];
  moved: number[];
}
export interface LocalsDetails {
  place: PlaceName;
  people: number;
  towns: number;
  holder: { person: PersonCard; since: Day; terms: number } | null;
  approval: number;
  revenue: number;
  spending: number;
  debt: number;
  cash: number;
  effort: number;
  servants: number;
  bond: number | null;
  laws: { law: number; value: number }[];
  mayors: { town: PlaceName; approval: number; asks: number; content: number; mayor: PersonCard | null }[];
  choice: number[] | null;
  offers: number[];
  country: number;
  region: number;
  neighbourhoods: { name: string; people: number }[];
}
export type MetricName =
  "approval" | "inflation" | "idle" | "debt" | "votes" | "violence" | "trust" | "service" | "fame" | "nothing";
export interface DecisionInfo {
  number: number;
  day: Day;
  act: Act;
  event: number;
  metric: MetricName;
  expected: number;
  months: number;
  before: number;
  seen: number | null;
}
export interface DecisionsDetails {
  decisions: DecisionInfo[];
  approval: number[] | null;
  months: Day[];
}
export interface MonthDetails {
  from: Day;
  to: Day;
  country: number;
  office: string | null;
  decided: { day: Day; act: Act; metric: MetricName; expected: number }[];
  home: EventInfo[];
  away: EventInfo[];
  approval: number[];
  inside: number;
  inflation: number;
  inflationBefore: number;
  came: number;
  went: number;
  next: { day: Day; law: number; stage: number }[];
  crisis: number | null;
}

/** What the player can do. The engine checks every one of them again. */
export type Act =
  | { do: "propose"; law: number; kind: number; values: number[] }
  | { do: "sign" | "veto" | "callVote" | "postpone" | "withdraw"; bill: number }
  | { do: "persuade" | "offer"; bill: number; party: number }
  | { do: "vote"; bill: number; yes: boolean }
  | { do: "search" | "dismiss" | "create" | "close" | "mediate"; body: number }
  | { do: "appoint"; body: number; person: number }
  | { do: "power"; body: number; power: number }
  | { do: "merge"; body: number; into: number }
  | { do: "invite" | "expel"; party: number }
  | { do: "budget"; area: number; change: number }
  | { do: "divide"; shares: number[] }
  | { do: "build"; work: number; town: number }
  | { do: "unblock"; work: number; how: number }
  | { do: "decide"; choice: number }
  | { do: "negotiate"; region: number; topic: number }
  | { do: "answer"; ask: number; yes: boolean }
  | { do: "inspect"; contract: number };
export type RefusalName =
  | "noOffice"
  | "notYourPower"
  | "otherLevel"
  | "wrongKind"
  | "noCapital"
  | "noMoney"
  | "gone"
  | "already"
  | "outOfLimits"
  | "notNow"
  | "tooYoung"
  | "noParty"
  | "notWanted"
  | "noMoreTerms"
  | "barred";

export interface GovernmentQuestions {
  rules: Record<string, never>;
  government: { country: number };
  bill: { number: number; country: number };
  preview: { law: number; kind: number; values: number[]; country: number };
  works: { country: number };
  office: Record<string, never>;
  locals: { kind: PlaceKind; id: number };
  decisions: Record<string, never>;
  month: Record<string, never>;
  act: Act;
}
export interface GovernmentAnswers {
  rules: RulesInfo;
  government: GovernmentDetails;
  bill: BillDetails;
  preview: PreviewDetails;
  works: WorksDetails;
  office: OfficeDetails | null;
  locals: LocalsDetails;
  decisions: DecisionsDetails;
  month: MonthDetails;
  act: { event?: number; refused?: RefusalName; needs?: number; has?: number };
}
