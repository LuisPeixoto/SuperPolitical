/** What the engine says about courts, press, the network, groups and secrets. The shapes are the ones of crates/sp-session/src/institutions.rs. */
import type { CompanyInfo, Day, EventInfo, PersonCard, PlaceName } from "./types.ts";

interface Named {
  pt: string;
  en: string;
  id?: string;
  icon?: string;
}
export interface InstitutionRules {
  watchers: Named[];
  evidence: Named[];
  practices: (Named & { id: string; trail: number; bodies: number[] })[];
  outletKinds: (Named & { id: string })[];
  outlets: { pt: string; en: string; kind: string }[];
  posts: (Named & { id: string; reach: number; risk: number })[];
  tones: (Named & { id: string })[];
  rumours: (Named & { id: string; person: boolean; harm: number })[];
  handles: string[];
  groups: (Named & { id: string; sector: number; crowd: number })[];
  offers: Named[];
  limits: Named[];
  agencyKinds: (Named & { id: string; free: number; term: number })[];
  agencies: { number: number; pt: string; en: string; body: number; kind: string }[];
  reports: Named[];
  goals: (Named & { id: string })[];
  guards: Named[];
  threats: Named[];
  names: string[];
}
export interface CaseInfo {
  number: number;
  practice: number;
  person: PersonCard;
  /** 0 the head, 1 a minister, 2 a region, 3 a town, 4 a leader and 5 nobody. */
  rank: number;
  office: PlaceName | null;
  body: number | null;
  company: CompanyInfo | null;
  owner: PersonCard | null;
  amount: number;
  since: Day;
  by: number;
  stage: number;
  opened: Day;
  due: Day;
  evidence: { kind: number; strength: number; day: Day }[];
  strength: number;
  danger: 0 | 1 | 2;
  years: [number, number];
  sentence: number;
  fine: number;
  stance: number;
  outcome: number;
  closed: Day | null;
  event: number;
  abroad: number | null;
}
interface House {
  members: number;
  /** For the end, undecided and with the government. */
  votes: [number, number, number];
  needed: number;
}
export interface JusticeDetails {
  place: PlaceName;
  mine: boolean;
  coin: string;
  risk: number;
  against: number;
  open: number;
  trust: number;
  courts: {
    independence: number;
    speed: number;
    crowding: number;
    defenders: number;
    rights: number;
    judges: number[];
    chief: PersonCard;
    mood: number;
    vacancy: Day | null;
    waiting: [number, number, number];
    names: { person: PersonCard; lean: number }[];
  };
  challenges: { number: number; law: number; kind: number; by: number; due: Day; falls: number }[];
  rulings: { law: number; kept: boolean; day: Day; event: number }[];
  contestable: { law: number; kind: number; falls: number }[];
  cases: CaseInfo[];
  inquiries: { case: number; until: Day; event: number }[];
  impeachment: {
    houses: [House, House];
    asked: { day: Day; vote: Day; requests: number; event: number } | null;
    last: { votes: [number, number, number]; event: number } | null;
  };
  hush: number;
  eyes: number[];
  press: number;
  jailed: { person: PersonCard; until: Day }[];
}
export interface OutletInfo {
  at: number;
  name: number;
  owner: CompanyInfo | null;
  economy: number;
  customs: number;
  stance: number;
  credit: number;
  audience: number;
  reporter: PersonCard | null;
  effect: number;
  dig: { done: number; since: Day; body: number | null } | null;
}
export interface ChatInfo {
  key: number;
  event: EventInfo;
  crowd: number;
  handle: number;
  digits: number;
  mood: number;
  words: number;
  hours: number;
  likes: number;
  shares: number;
  replies: number;
}
export interface TrendInfo {
  event: EventInfo;
  mentions: number;
  good: number;
}
export interface RumourInfo {
  number: number;
  kind: number;
  person: PersonCard | null;
  since: Day;
  shares: number;
  /** 0 growing, 1 denied, 2 checked and 3 faded. */
  state: number;
  check: Day | null;
  event: number;
}
export interface MediaDetails {
  place: PlaceName;
  mine: boolean;
  press: number;
  rights: number;
  outlets: OutletInfo[];
  facts: EventInfo[];
  chats: ChatInfo[];
  trends: TrendInfo[];
  rumours: RumourInfo[];
  account: boolean;
}
export interface PostInfo {
  number: number;
  day: Day;
  kind: number;
  tone: number;
  about: number;
  moods: number[];
  likes: number;
  shares: number;
  replies: number;
  twisted: boolean;
  event: number | null;
}
export interface NetworkDetails {
  person: PersonCard;
  place: PlaceName;
  followers: number;
  before: number;
  bots: number;
  posts: PostInfo[];
  tired: number;
  live: { watching: number; asks: number[]; said: number } | null;
  follows: PersonCard[];
  reacted: [number, number][];
  chats: ChatInfo[];
  trends: TrendInfo[];
  rumours: RumourInfo[];
  opinion: number[];
  truth: number[];
  loud: { person: PersonCard; party: number; followers: number; feeling: number; bond: number }[];
}
export interface GroupInfo {
  kind: number;
  person: PersonCard;
  company: CompanyInfo | null;
  bond: number;
  law: number;
  way: 1 | -1;
  offer: number;
  /** 0 waiting, 1 received, 2 refused and 3 promised. */
  answer: number;
  until: Day;
}
export interface LobbyDetails {
  place: PlaceName;
  mine: boolean;
  coin: string;
  weights: number[];
  agenda: boolean;
  open: number;
  clean: boolean;
  groups: GroupInfo[];
  gifts: { group: number; kind: number; amount: number; answer: number; until: Day }[];
  bills: {
    number: number;
    law: number;
    stage: number;
    push: number;
    sides: { group: number; weight: number; want: number }[];
  }[];
}
export interface AgencyInfo {
  number: number;
  director: PersonCard | null;
  until: Day | null;
  free: number;
  record: number;
  skill: number;
}
export interface ReportInfo {
  number: number;
  kind: number;
  country: PlaceName | null;
  person: PersonCard | null;
  value: number;
  sure: number;
  sources: number;
  day: Day;
  event: number;
}
export interface IntelligenceDetails {
  place: PlaceName;
  mine: boolean;
  coin: string;
  skill: number;
  guard: number[];
  money: number;
  budget: number;
  agents: number;
  threats: number[];
  operations: {
    number: number;
    name: number;
    target: PlaceName;
    goal: number;
    cost: number;
    chance: number;
    due: Day;
  }[];
  service: {
    director: PersonCard;
    loyalty: number;
    leaks: number;
    before: number;
    suspect: PersonCard | null;
    watched: boolean;
    friend: { place: PlaceName; until: Day } | null;
    sharing: PlaceName | null;
    illegal: boolean;
    reports: ReportInfo[];
    known: { place: PlaceName; goal: number; until: Day }[];
  } | null;
}
/** What a court or a parliament took from the player. */
export interface CourtInfo {
  barred: Day | null;
  fine: number | null;
  years: number | null;
  jailed: Day | null;
  open: { practice: number; stage: number } | null;
  vote: { votes: [number, number, number]; event: number } | null;
}

export type Measure =
  | { watch: "cooperate" | "defend" | "hush"; case: number }
  | { watch: "buySupport" | "fraud" | "endLive" | "watch" | "watchOpposition" | "newDirector" }
  | { watch: "contest"; law: number }
  | { watch: "judge" | "answer"; choice: number }
  | { watch: "post"; kind: number; tone: number; about: number; days: number }
  | { watch: "unpost" | "callBack"; number: number }
  | { watch: "react"; post: number; how: number }
  | { watch: "follow"; person: number; on: boolean }
  | { watch: "rumour"; number: number; how: number }
  | { watch: "receive" | "refuse" | "promise"; group: number }
  | { watch: "gift"; take: boolean }
  | { watch: "agenda"; open: boolean }
  | { watch: "director"; agency: number; close: boolean }
  | { watch: "operate"; target: number; goal: number }
  | { watch: "service"; money: number }
  | { watch: "share"; accept: boolean };

type Nothing = Record<string, never>;
export interface InstitutionQuestions {
  institutionRules: Nothing;
  justice: { country: number };
  media: { country: number };
  network: Nothing;
  postPreview: { kind: number; tone: number; about: number };
  lobby: { country: number };
  agencies: { country: number };
  intelligence: { country: number };
  plan: { target: number; goal: number };
  measure: Measure;
}
export interface InstitutionAnswers {
  institutionRules: InstitutionRules;
  justice: JusticeDetails;
  media: MediaDetails;
  network: NetworkDetails;
  postPreview: { moods: number[]; risk: number };
  lobby: LobbyDetails;
  agencies: { mine: boolean; agencies: AgencyInfo[] };
  intelligence: IntelligenceDetails;
  plan: { cost: number; chance: number };
  measure: { event?: number; refused?: string };
}
