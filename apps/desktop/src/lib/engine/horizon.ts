/** What the engine says about science, nature, markets, the company, a post abroad, forecasts and advisers (crates/sp-session/src/horizon.rs). */
import type { Tool } from "./lives.ts";
import type { CompanyInfo, Day, PersonCard, PlaceName, Told } from "./types.ts";

interface Named {
  id: string;
  pt: string;
  en: string;
}
interface Noted extends Named {
  notePt: string;
  noteEn: string;
}
export interface HorizonRules {
  culture: CultureRules;
  progress: {
    areas: Named[];
    technologies: (Noted & {
      area: string;
      column: number;
      needs: string[];
      sector: number;
      months: number;
      year: number;
      gain: number;
      jobs: number;
      carbon: number;
    })[];
    dangers: (Named & { icon: string })[];
    illnesses: Named[];
    answers: (Named & { cut: number; mood: number })[];
    rules: Named[];
  };
  markets: {
    goods: (Named & { unitPt: string; unitEn: string })[];
    coins: Named[];
    funds: Named[];
    chances: (Noted & { public: boolean })[];
    missions: (Named & { days: number })[];
  };
}
export interface TechnologyInfo {
  at: number;
  level: number;
  state: "done" | "open" | "closed";
  pushed: boolean;
  since: Day | null;
  months: number;
  gain: number;
  jobs: number;
  first: { place: PlaceName; day: Day; event: number } | null;
  rivals: PlaceName[];
  known: number;
}
export interface ScienceDetails {
  place: PlaceName;
  mine: boolean;
  coin: string;
  invest: number;
  average: number;
  people: number;
  patents: number;
  patentsBefore: number;
  rank: number;
  mark: number;
  technologies: TechnologyInfo[];
  public: number;
  grants: number;
  technical: number;
  back: boolean;
  left: number;
  went: { place: PlaceName; share: number }[];
  centres: { region: PlaceName; area: number; strength: number }[];
  race: { place: PlaceName; mark: number; rank: number }[];
}
export interface DisasterInfo {
  number: number;
  kind: number;
  region: PlaceName;
  day: Day;
  strength: number;
  dead: number;
  homeless: number;
  cost: number;
  event: number;
}
export interface EnvironmentDetails {
  place: PlaceName;
  mine: boolean;
  coin: string;
  cleared: number;
  clearedBefore: number;
  planted: number;
  forest: number;
  kept: number;
  emissions: number;
  emissionsBefore: number;
  first: number;
  world: number;
  warming: number;
  warmingBefore: number;
  recycled: number;
  waste: number;
  rivers: number;
  past: [number, number][];
  paths: [number[], number[], number[]];
  year: number;
  dangers: { kind: number; region: PlaceName; chance: number; cost: number }[];
  regions: { region: number; level: number; fire: number }[];
  recent: DisasterInfo[];
  rules: number[];
  price: number;
  sells: boolean;
  sold: number;
  spare: number;
  clean: number;
  goal: number;
  inspectors: number;
  minister: { person: PersonCard; loyalty: number } | null;
}
export interface OutbreakDetails {
  mine: boolean;
  coin: string;
  costs: number[];
  plans: number;
  medicines: number;
  research: number;
  outbreak: {
    illness: number;
    open: boolean;
    since: Day;
    ended: Day | null;
    pace: number;
    /** The neighbour that the country trusts the least. */
    neighbour: number | null;
    alert: number;
    regions: number;
    weeks: number[];
    had: number;
    dead: number;
    answers: (Day | null)[];
    event: number;
    worst: { region: PlaceName; ill: number }[];
  } | null;
}
export interface PriceInfo {
  now: number;
  day: number;
  month: number;
  year: number;
  days: number[];
  months: number[];
}
export interface MarketDetails {
  place: PlaceName;
  coin: string;
  governs: boolean;
  home: boolean;
  index: PriceInfo;
  dollar: Told;
  long: number;
  risk: number;
  shares: (PriceInfo & { company: CompanyInfo; which: number })[];
  bonds: { kind: number; yield: number }[];
  funds: { which: number; yield: number }[];
  property: PriceInfo;
  goods: (PriceInfo & { which: number })[];
  coins: (PriceInfo & { which: number })[];
  money: { which: number; code: string; value: number }[];
  wealth: {
    coin: string;
    savings: number;
    worth: number;
    blind: boolean;
    past: number[];
    positions: { kind: number; which: number; value: number; paid: number; of: CompanyInfo | string | null }[];
  } | null;
}
export type AssetDetails = PriceInfo & { company?: CompanyInfo; coin?: string };
export interface FirmInfo {
  name: string;
  sector: number;
  founded: Day;
  own: number;
  value: number;
  staff: number;
  cash: number;
  debt: number;
  risk: number;
  brand: number;
  quality: number;
  month: [number, number] | null;
  before: [number, number] | null;
  year: [number, number];
  months: [number, number][];
  share: number;
  dials: number[];
  least: number[];
  most: number[];
  wage: number;
  demand: number | null;
  capacity: number;
  partners: { person: PersonCard; share: number; mood: number; since: Day; asks: number }[];
  branches: { place: PlaceName; staff: number; share: number; since: Day }[];
  branchCost: number;
  rivals: { company: CompanyInfo; share: number }[];
  chances: { number: number; kind: number; value: number; until: Day }[];
  contracts: number;
  limit: number;
}
export interface FirmDetails {
  coin: string;
  person: PersonCard;
  savings: number;
  governs: boolean;
  serves?: boolean;
  home: PlaceName;
  cost: number;
  firm: FirmInfo | null;
}
export interface PostingDetails {
  diplomat: boolean;
  posting: {
    host: PlaceName;
    since: Day;
    done: [number, number];
    chances: number[] | null;
    trust: number;
    mission: { kind: number; due: Day; chance: number } | null;
  } | null;
}
export type Fan = [number, number, number];
export interface ForecastAnswer {
  place: PlaceName;
  coin: string;
  years: number;
  copies: number;
  /** People without work, prices, debt, support, production against today, dollar and poverty. */
  fans: Fan[][];
  past: number[][];
  moved: Fan[] | null;
  /** Copies with the same person governing, the same party, a war, a shortage of energy and a recession. */
  counts: [number, number, number, number, number];
  confidence: number;
  oil: number;
  today: Day;
}
export interface ForecastDetails {
  running: boolean;
  /** Microseconds that a day of one copy takes in this computer. */
  pace: number;
  /** The neighbour that the country trusts the least. */
  neighbour: number | null;
  done?: number;
  copies?: number;
  refused?: string;
  answer: ForecastAnswer | null;
}
export interface AdviserInfo {
  body: number;
  person: PersonCard;
  skill: number;
  loyalty: number;
  agrees: number;
  goals: number[];
  right: number | null;
  expected: number;
  told: { topic: number; day: Day; due: Day; now: number; said: number; real: number | null; right: boolean | null }[];
}
export interface FactInfo {
  key: string;
  value: number;
  unit: "percent" | "money" | "usd" | "people" | "count" | "seats" | "area" | "tonnes" | "degrees";
  source: string;
  route: string;
}
export interface AdviceDetails {
  answer: string;
  body: number;
  asked?: number;
  person?: PersonCard;
  coin?: string;
  facts: FactInfo[];
  skill?: number;
  loyalty?: number;
  topic?: number | null;
}

export type Plan =
  | { plan: "push"; technology: number; on: boolean }
  | { plan: "invest"; share: number }
  | { plan: "grants" | "technical"; level: number }
  | { plan: "back"; on: boolean }
  | { plan: "rule"; which: number; level: number }
  | { plan: "carbon"; sell: boolean }
  | { plan: "answer"; which: number };
/** Money goes in the money of the country, and the session turns it into the one of the simulation. */
export type Venture =
  | { venture: "buy"; kind: number; which: number; money: number }
  | { venture: "sell"; kind: number; which: number; part: number }
  | { venture: "blind"; on: boolean }
  | { venture: "open"; name: string; sector: number }
  | { venture: "dial"; which: number; value: number }
  | { venture: "branch"; town: number }
  | { venture: "grow" | "investor" | "close" }
  | { venture: "buyOut"; person: number }
  | { venture: "borrow" | "repay"; money: number }
  | { venture: "chance"; number: number; take: boolean }
  | { venture: "post"; country: number }
  | { venture: "mission"; kind: number }
  | { venture: "banker"; how: number };

/** Life outside politics (EXT-01). */
export interface CultureRules {
  faiths: { id: string; pt: string; en: string }[];
  sectors: { id: string; pt: string; en: string }[];
  clubs: { pt: string[]; en: string[] };
}
export interface CultureDetails {
  place: PlaceName;
  mine: boolean;
  coin: string;
  /** From 0 to 100. */
  pride: number;
  prideBefore: number;
  visitors: number;
  visitorsBefore: number;
  weight: number;
  receives: number;
  sport: {
    team: number;
    rank: number | null;
    chance: number;
    titles: number;
    next: Day | null;
    clubs: { town: PlaceName; which: number; fans: number }[];
    last: { day: Day; event: number; best: PlaceName[]; received: boolean; fresh: boolean } | null;
  };
  tourism: {
    campaign: number;
    open: boolean;
    cost: number;
    regions: { region: PlaceName; visitors: number }[];
  };
  culture: { jobs: number; level: number; money: number }[];
  faiths: { share: number; trust: number | null; met: Day | null }[];
  /** Rent and pay of each month, against 100 on the first day. */
  rents: [number, number][];
  homes: number;
  shops: {
    sales: number | null;
    confidence: number;
    internet: number;
    signal: number;
    online: number;
    traffic: number;
    transport: number;
  };
}
export type Custom =
  | { custom: "campaign"; level: number }
  | { custom: "visas"; open: boolean }
  | { custom: "culture"; which: number; level: number }
  | { custom: "receive" }
  | { custom: "meet"; faith: number };

interface Done {
  event?: number;
  refused?: string;
}
type Nothing = Record<string, never>;
export interface HorizonQuestions {
  horizonRules: Nothing;
  science: { country: number };
  environment: { country: number };
  outbreak: { country: number };
  market: { country: number };
  asset: { kind: number; which: number };
  firm: Nothing;
  posting: Nothing;
  beginForecast: { country: number; changes: Tool[]; years: number; copies: number };
  forecast: { country: number };
  stopForecast: Nothing;
  advisers: Nothing;
  advise: { body: number; question?: string; text?: string };
  askAdviser: { ask: "future"; body: number; topic: number };
  planAhead: Plan;
  venture: Venture;
  culture: { country: number };
  custom: Custom;
}
export interface HorizonAnswers {
  horizonRules: HorizonRules;
  science: ScienceDetails;
  environment: EnvironmentDetails;
  outbreak: OutbreakDetails;
  market: MarketDetails;
  asset: AssetDetails;
  firm: FirmDetails;
  posting: PostingDetails;
  beginForecast: { copies: number };
  forecast: ForecastDetails;
  stopForecast: { running: false };
  advisers: { advisers: AdviserInfo[]; questions: { id: string; body: number }[] };
  advise: AdviceDetails;
  askAdviser: Done;
  planAhead: Done;
  culture: CultureDetails;
  custom: Done;
  venture: Done;
}
