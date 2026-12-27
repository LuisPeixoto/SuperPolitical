import type { AffairAnswers, AffairQuestions, DealsInfo, DoorsInfo } from "./affairs.ts";
import type { ExpansionAnswers, ExpansionQuestions } from "./expansion.ts";
import type { HorizonAnswers, HorizonQuestions } from "./horizon.ts";
import type { InstitutionAnswers, InstitutionQuestions } from "./institutions.ts";
import type { KnownInfo, LifeAnswers, LifeQuestions, Relative } from "./lives.ts";
import type { CastInfo, Said, StoryAnswers, StoryQuestions } from "./story.ts";
import type { SupplyAnswers, SupplyQuestions } from "./supply.ts";
import type { PublicAnswers, PublicQuestions } from "./public.ts";
import type { WayAnswers, WayQuestions } from "./ways.ts";
import type { FarAnswers, FarQuestions } from "./far.ts";
import type { RegimeAnswers, RegimeQuestions } from "./regimes.ts";
import type { ElectionAnswers, ElectionQuestions } from "./elections.ts";
import type { GovernmentAnswers, GovernmentQuestions } from "./government.ts";

// What the interface asks the engine and what it answers. The other side is crates/sp-session.
import type { Looks } from "../ui/face.ts";

/** Days since 1 January 1970. */
export type Day = number;
export type PlaceKind = "country" | "region" | "town";
export interface PlaceId {
  kind: PlaceKind;
  id: number;
}

export interface CountryInfo {
  code: string;
  name: string;
  namePt: string;
  continent: string;
  /** Sovereign, dependent or disputed. */
  standing: 0 | 1 | 2;
  regionWord: string;
  townWord: string;
  regions: [number, number];
  towns: [number, number];
  label: [number, number];
  room: number;
  color: number;
}

/** Name, country, longitude and latitude of the label, room for it, and short name. */
export type RegionInfo = [string, number, number, number, number, string];

export interface WorldInfo {
  version: string;
  countries: CountryInfo[];
  regions: RegionInfo[];
  areas: [string, string, string, number, number][];
  sources: [string, string, string, string][];
  towns: number;
  places: number;
  /** Everybody in the world on the first day. */
  people: number;
}

export interface Pulse {
  id?: string;
  mode?: "career" | "observer" | "sandbox";
  day?: Day;
  /** Days for each second. */
  speed?: number;
  advancing?: boolean;
  stoppedBy?: number | null;
  /** The time stopped because this day has something to live. */
  scene?: boolean;
  news?: number[];
  saved?: Day;
  problem?: string | null;
  /** Microseconds of a day. */
  cost?: number;
  past?: Day | null;
  creating?: number;
  /** The world is shared with other people, and its time is of everybody. */
  shared?: { world: string; seconds: number; paused: boolean };
}

export interface PlaceName extends PlaceId {
  name: string;
  namePt?: string;
  code?: string;
  country?: number;
  region?: number;
}

export interface PersonCard {
  id: number;
  name: string;
  female: boolean;
  age: number;
  alive: boolean;
  looks: Looks;
  you: boolean;
}

export type Confidence = "official" | "estimated" | "generated";
export interface Origin {
  confidence: Confidence;
  /** The value moves with the simulation. Its origin is where it started. */
  live?: boolean;
  source: string;
  period: string;
  how: string;
}
export interface FigureValue {
  value: number | null;
  origin: Origin;
}
export type FigureName =
  | "population"
  | "area"
  | "gdp"
  | "income"
  | "revenue"
  | "spending"
  | "debt"
  | "labourForce"
  | "unemployed"
  | "companies"
  | "schoolPlaces"
  | "hospitalBeds"
  | "homicides"
  | "development"
  | "gdpPerPerson"
  | "incomePerPerson"
  | "unemployment"
  | "bedsPerTenThousand"
  | "homicidesPerHundredThousand"
  | "debtOfRevenue"
  | "density";

export interface Leader {
  person: PersonCard;
  since: Day;
  terms: number;
}
export interface VoteRule {
  next: Day | null;
  last: Day | null;
  every: number | null;
  limit: number;
  confidence: Confidence;
  source: string;
  note: string;
}
export interface PlaceDetails {
  place: PlaceName;
  day: Day;
  country: PlaceName;
  region?: PlaceName;
  people: { total: number; ages: number[]; incomes: number[]; schooled: number | null; working: number | null };
  figures: Record<FigureName, FigureValue>;
  social: SocialInfo;
  /** Percent of what is made there that comes from each sector. */
  makes: number[];
  leader: Leader | null;
  above?: (Leader | null)[];
  calendar: Partial<Record<"head" | "legislature" | "region" | "town", VoteRule>>;
  capital?: string | null;
  standing?: 0 | 1 | 2;
  continent?: string;
  changes?: { births: number; deaths: number };
  divisions?: { regions?: number; towns: number };
  code?: string;
  /** What it lives from (from 1, as in the layer of areas), its size in km² and the forces with a base there. */
  land?: { kind: number; area: number; bases: number[] };
  places?: {
    count: number;
    /** Name, people, longitude, latitude, whether it is a part of a larger place, and height in metres. */ largest: [
      string,
      number,
      number,
      number,
      boolean,
      number,
    ][];
  };
}

export interface TownRow {
  place: PlaceName;
  leader: PersonCard | null;
  people: number;
  gdp: number;
  gdpPerPerson: number;
  unemployment: number;
  development: number;
  density: number;
}

export interface EventInfo {
  id: number;
  day: Day;
  /** The number of `EventKind` in crates/sp-core: 1 the world began, 2 election, 3 took office, and so on. */
  kind: number;
  place: PlaceName | null;
  person: PersonCard | null;
  left: PersonCard | null;
  /** 0 head of the country, 1 parliament, 2 regions, 3 municipalities. */
  tier: number | null;
  offices: number | null;
  age: number | null;
  causes: number[];
  /** Percentages, amounts and counts of what changed. Each kind of event has some of them. */
  change: number | null;
  rate: number | null;
  share: number | null;
  taxes: number | null;
  /** In dollars of the first day. */
  money: number | null;
  people: number | null;
  topic: number | null;
  sector: number | null;
  notch: number | null;
  companies: CompanyInfo[];
  /** Numbers of the rules: a law, a party, a ministry, a kind of work, a crisis and what was chosen in it. */
  law: number | null;
  party: number | null;
  body: number | null;
  work: number | null;
  crisis: number | null;
  choice: number | null;
  yes: number | null;
  no: number | null;
  worked: boolean | null;
  cause: number | null;
  /** Which office, as in `RaceLine`. */
  seat: number | null;
  second: number | null;
  other: PersonCard | null;
  /** Between countries: another one, a region and numbers of the rules of the world. */
  country: PlaceName | null;
  region: PlaceName | null;
  treaty: number | null;
  conflict: number | null;
  bloc: number | null;
  motion: number | null;
  dispute: number | null;
  dead: number | null;
  refugees: number | null;
  source: number | null;
  /** About people: a trade, how high in it, a mark from 0 to 100 and a tool of a free world. */
  profession: number | null;
  level: number | null;
  score: number | null;
  tool: number | null;
  /** About institutions, by their numbers in the rules. */
  practice: number | null;
  evidence: number | null;
  watcher: number | null;
  years: number | null;
  outlet: number | null;
  rumour: number | null;
  goal: number | null;
  group: number | null;
  agency: number | null;
  technology: number | null;
  danger: number | null;
  illness: number | null;
  asset: number | null;
  faith: number | null;
}
export type Subject =
  | "elections"
  | "offices"
  | "deaths"
  | "years"
  | "parliaments"
  | "economy"
  | "companies"
  | "society"
  | "nature"
  | "rates"
  | "laws"
  | "government"
  | "works"
  | "mine"
  | "races"
  | "causes"
  | "diplomacy"
  | "conflicts"
  | "lives"
  | "justice"
  | "secrets"
  | "science";

/** The services and the social indicators of a place. Percentages, except where the name says another thing. */
export interface SocialInfo {
  poverty: number;
  inequality: number;
  /** In years. */
  life: number;
  /** For a thousand births. */
  babies: number;
  literacy: number;
  schooling: number;
  hunger: number;
  sanitation: number;
  health: number;
  /** From 0 to 1000, like the next one. */
  development: number;
  mobility: number;
  /** Homicides for a hundred thousand people. */
  violence: number;
  content: number;
  /** Health, education, transport, water, energy, internet, safety, housing: from 0 to 100. */
  offers: number[];
}

/** A number, how much it changed in a year and its line of two years. */
export interface Told {
  value: number;
  change: number | null;
  trend: number[];
}
export interface Money {
  code: string;
}
export interface CompanyInfo {
  id: number;
  family: string;
  style: number;
  sector: number;
  place: PlaceName;
  country: PlaceName;
  owner: PersonCard | null;
  control: number;
  founded: Day;
  ended: Day | null;
  share: number;
  staff: number;
  revenue: number;
  profit: number;
  debt: number;
  risk: number;
  growth: number;
  capital?: number;
}
export interface SectorInfo {
  sector: number;
  output: number;
  share: number;
  jobs: number;
  named?: number;
}
export interface Banker {
  person: PersonCard;
  until: Day;
  hardness: number;
  independence: number;
  credibility: number;
}
export interface DebtPaths {
  base: number[];
  tighter: number[];
  looser: number[];
}
export type EconomyIndicator =
  | "nominal"
  | "product"
  | "each"
  | "growth"
  | "inflation"
  | "idle"
  | "income"
  | "leastWage"
  | "power"
  | "productivity"
  | "balance"
  | "exports"
  | "imports"
  | "dollar"
  | "debt"
  | "foreign"
  | "consumption"
  | "savings"
  | "inequality"
  | "confidence";
export interface EconomyDetails {
  place: PlaceName;
  money: Money;
  indicators: Record<EconomyIndicator, Told>;
  policy: number;
  target: number;
  debtPaths: DebtPaths;
  sectors: SectorInfo[];
  areas: number[];
  partners: { place: PlaceName; sells: number; buys: number }[];
  companies: CompanyInfo[];
  count: number;
  banker: Banker | null;
  inRecession: boolean;
}
export interface BudgetDetails {
  place: PlaceName;
  year: number;
  money: Money;
  product: number;
  revenue: number;
  spending: number;
  deficit: number;
  deficitShare: number;
  taxes: { amount: number; rate: number }[];
  areas: { area: number; own: number; before: number; regions: number; towns: number }[];
  mandatory: { pensions: number; interest: number; regions: number; towns: number };
  local: { regions: number; towns: number; own: number };
  debt: {
    total: number;
    share: number;
    rate: number;
    premium: number;
    notch: number;
    families: number;
    abroad: number;
    reserves: number;
    sold: number;
    paths: DebtPaths;
  };
  result: number[];
  months: Day[];
  next: Day;
}
export interface BankDetails {
  place: PlaceName;
  money: Money;
  users: PlaceName[];
  banker: Banker | null;
  policy: number;
  target: number;
  inflation: number;
  expected: number;
  real: number;
  neutral: number;
  lending: number;
  requirement: number;
  reserves: number;
  reservesInMonths: number;
  credit: number;
  families: number;
  companies: number;
  circulating: number;
  deposits: number;
  unpaid: [number, number];
  capital: number;
  banks: CompanyInfo[];
  months: Day[];
  policies: number[];
  inflations: number[];
  dollar: Told;
  reforms: number;
  heat: number;
  parts: number[];
  day: Day;
}
export interface TradeDetails {
  deals: DealsInfo;
  place: PlaceName;
  sells: number[];
  buys: number[];
  exports: Told;
  imports: Told;
  balance: number;
  openness: number;
  tariff: number;
  prices: number[];
  scarce: number[];
  worth: number;
  abroad: number;
  invested: number;
  partners: {
    place: PlaceName;
    sells: number;
    buys: number;
    share: number;
    mostSold: number | null;
    mostBought: number | null;
  }[];
}
export interface CompaniesDetails {
  place: PlaceName;
  money: Money;
  count: number;
  opened: number;
  closed: number;
  merged: number;
  sectors: SectorInfo[];
  companies: CompanyInfo[];
  employed: number;
  growth: number;
  profits: number;
  unpaid: number;
}
export type SocialIndicator =
  | "people"
  | "births"
  | "deaths"
  | "life"
  | "migration"
  | "idle"
  | "poverty"
  | "inequality"
  | "literacy"
  | "schooling"
  | "hunger"
  | "sanitation"
  | "health"
  | "development"
  | "mobility"
  | "babies";
export interface SocietyDetails {
  place: PlaceName;
  ages: number[];
  incomes: number[];
  indicators: Record<SocialIndicator, Told>;
  groups: { group: number; mood: number; change: number; people: number }[];
  approval: number;
  trust: number;
  divided: number;
  protest: number;
  worst: number;
  regions: { place: PlaceName; people: number; social: SocialInfo }[];
}
export interface ServicesDetails {
  place: PlaceName;
  beds: number;
  busy: number;
  missingBeds: number;
  waiting: number;
  doctors: number;
  vaccinated: number;
  health: number;
  epidemic: { months: number; severity: number } | null;
  sinceEpidemic: number;
  life: Told;
  babies: Told;
  literacy: Told;
  schooling: Told;
  school: number;
  places: number;
  pupils: number;
  teachers: number;
  outside: number;
  stages: number[];
  regions: { place: PlaceName; people: number; health: number; school: number }[];
}
export interface SafetyDetails {
  place: PlaceName;
  homicides: Told;
  killed: number;
  safety: number;
  others: { robbery: number; home: number; online: number; solved: number };
  causes: { cause: number; weight: number; usual: number }[];
  regions: { place: PlaceName; people: number; homicides: number; gangs: number; safety: number }[];
  spent: number;
}
export interface MigrationDetails {
  policy: DoorsInfo;
  place: PlaceName;
  arrived: number;
  left: number;
  wholeYear: boolean;
  from: { place: PlaceName; people: number }[];
  to: { place: PlaceName; people: number }[];
  reasons: number[];
  regions: { place: PlaceName; people: number; left: number; arrived: number; net: number }[];
  growing: { place: PlaceName; growth: number; people: number }[];
  shrinking: { place: PlaceName; growth: number; people: number }[];
  net: Told;
}
export const indicatorNames = [
  "product",
  "growth",
  "inflation",
  "idle",
  "policy",
  "dollar",
  "debt",
  "deficit",
  "balance",
  "each",
  "income",
  "confidence",
  "approval",
  "people",
  "poverty",
  "inequality",
  "life",
  "babies",
  "literacy",
  "schooling",
  "hunger",
  "sanitation",
  "health",
  "development",
  "homicides",
  "defence",
  "readiness",
  "strength",
  "worldTrust",
  "tension",
  "clean",
  "carbon",
  "margin",
  "companies",
  "profits",
  "roads",
  "water",
  "grid",
  "internet",
] as const;
export type IndicatorName = (typeof indicatorNames)[number];
export interface IndicatorDetails {
  place: PlaceName;
  money: Money;
  value: number;
  change: number | null;
  months: Day[];
  line: number[];
  /** The country in the middle of the world: the position of the month and the value. */
  world: [number, number][];
  middle: number;
  target: number | null;
  parts: { key: string; value: number; share?: number }[];
  origin: Origin;
  hurts: boolean;
  closed: boolean;
  regions: { place: PlaceName; value: number }[];
  since: Day;
  why: EventInfo[] | null;
}

export interface TraitsInfo {
  looks: number[];
  beliefs: number[];
  nature: number[];
  skills: number[];
  profession: number;
  degree: number;
  goals: number[];
}
export interface PersonDetails extends PersonCard {
  birth: Day;
  death: Day | null;
  country: PlaceName;
  home?: PlaceName;
  mortal?: boolean;
  traits: TraitsInfo;
  studied: Day;
  office: { place: PlaceName; since: Day; terms: number } | null;
  family: Relative[];
  known: KnownInfo;
  relations: { person: PersonCard; kind: "before" | "after" | "above" | "below"; place?: PlaceName }[];
  life: EventInfo[];
}

export interface Character {
  given: string;
  family: string;
  female: boolean;
  birth: Day;
  town: number;
  traits: TraitsInfo;
  mortal: boolean;
  /** The office to begin with, by its name in the rules. */
  office?: string | null;
}

export interface SavedGame {
  id: string;
  size: number;
  /** Seconds since 1970, by the clock of the computer. */
  when: number;
  seed?: string;
  start?: Day;
  day?: Day;
  forward?: boolean;
  open?: boolean;
  /** The first day that can be seen again. */
  from?: Day;
  /** Made by an older version. */
  old?: boolean;
  problem?: string;
  about?: {
    mode?: "career" | "observer";
    base?: string;
    scenario?: string | null;
    seedText?: string;
    name?: string;
    looks?: number[];
    female?: boolean;
    birth?: Day;
    alive?: boolean;
    town?: string;
    profession?: number;
    office?: PlaceName | null;
    people?: number;
    /** What waits for the player, and who is in it. */
    hook?: Said;
    who?: CastInfo | null;
  };
}

export interface MonthlySeries {
  months: Day[];
  people: number[];
  children: number[];
  old: number[];
  births: number[];
  deaths: number[];
}
export interface Totals extends Record<
  "day" | "people" | "children" | "old" | "births" | "deaths" | "product",
  number
> {
  economy: Record<"inflation" | "idle" | "debt" | "poverty" | "life", number> | null;
}

interface Found<Row> {
  count: number;
  rows: Row[];
}
export type FoundPlace = PlaceName & { people: number; regionName?: string };
export type FoundPerson = PersonCard & { office: PlaceName | null; country: PlaceName };
export interface SearchResult {
  countries: Found<FoundPlace>;
  regions: Found<FoundPlace>;
  towns: Found<FoundPlace>;
  people: Found<FoundPerson>;
}

export type SummaryName = "people" | "births" | "deaths" | "children" | "old";
export type EconomySummary = "product" | "inflation" | "idle" | "policy" | "dollar" | "debt" | "approval";

export interface Stops {
  elections: boolean;
  leaders: boolean;
  deaths: boolean;
  crises: boolean;
  mine: boolean;
  /** The day brings something to live. */
  scenes?: boolean;
  country: number | null;
}
export type Step = "day" | "week" | "month" | "year";
export type LayerName =
  | "economy"
  | "demographics"
  | "elections"
  | "social"
  | "infrastructure"
  | "poverty"
  | "inequality"
  | "idle"
  | "mood"
  | "housing"
  | "health"
  | "education"
  | "violence"
  | "moves"
  | "votes"
  | "military"
  | "diplomatic"
  | "trade"
  | "energy"
  | "environment"
  | "safety"
  | "logistics"
  | "areas";

type Nothing = Record<string, never>;
export interface Questions
  extends
    GovernmentQuestions,
    ElectionQuestions,
    AffairQuestions,
    LifeQuestions,
    StoryQuestions,
    SupplyQuestions,
    PublicQuestions,
    RegimeQuestions,
    FarQuestions,
    WayQuestions,
    InstitutionQuestions,
    HorizonQuestions,
    ExpansionQuestions {
  contract: Nothing;
  data: Nothing;
  names: { west: number; south: number; east: number; north: number; limit: number };
  town: { id: number };
  cities: { text: string; limit: number; country?: number; region?: number };
  games: Nothing;
  create: {
    seed: string;
    start: Day;
    player: Character | null;
    forward: boolean;
    free?: boolean;
    base?: string | null;
    scenario?: string | null;
  };
  invent: { country: number; number: number; female: boolean | null };
  open: { id: string };
  close: Nothing;
  save: Nothing;
  delete: { id: string };
  branch: { id: string; day: Day | null };
  check: Nothing;
  copies: Nothing;
  pulse: Nothing;
  clock: { speed?: number; advance?: Step | "decade"; stops?: Stops };
  place: PlaceId & { past?: boolean };
  towns: {
    kind?: PlaceKind;
    id?: number;
    sort?: "people" | "name" | "gdpPerPerson" | "unemployment" | "development" | "density";
    ascending?: boolean;
    limit: number;
  };
  compare: { country: number | null; day: Day | null };
  person: { id: number | null };
  events: { kind?: PlaceKind; id?: number; before?: number | null; limit: number; only?: Subject[] };
  event: { id: number };
  series: { country: number | null };
  summary: { country: number | null };
  economy: { country: number };
  budget: { country: number };
  bank: { country: number };
  trade: { country: number };
  companies: { country: number };
  society: { country: number };
  services: { country: number };
  safety: { country: number };
  migration: { country: number };
  indicator: { name: IndicatorName; country: number };
  past: { day: Day | null };
  search: { text: string; limit: number };
}
export type Asked = keyof Questions;
/** The questions about one country as a whole. */
export type CountryQuestion =
  | "science"
  | "environment"
  | "market"
  | "culture"
  | "justice"
  | "media"
  | "lobby"
  | "intelligence"
  | "economy"
  | "budget"
  | "bank"
  | "trade"
  | "companies"
  | "society"
  | "services"
  | "safety"
  | "migration"
  | "government"
  | "works"
  | "relations"
  | "forces"
  | "energy";
export interface Answers
  extends
    GovernmentAnswers,
    ElectionAnswers,
    AffairAnswers,
    LifeAnswers,
    StoryAnswers,
    SupplyAnswers,
    PublicAnswers,
    RegimeAnswers,
    FarAnswers,
    WayAnswers,
    InstitutionAnswers,
    HorizonAnswers,
    ExpansionAnswers {
  contract: number;
  data: WorldInfo;
  /** Name, longitude, latitude, people, municipality and whether it is a capital. */
  names: [string, number, number, number, number, boolean][];
  town: FoundPlace;
  cities: Found<FoundPlace>;
  games: SavedGame[];
  create: Pulse;
  invent: { given: string; family: string; female: boolean; age: number; traits: TraitsInfo };
  open: Pulse;
  close: null;
  save: Pulse;
  delete: null;
  branch: string;
  check: { faults: string[]; events: number };
  copies: Day[];
  pulse: Pulse;
  clock: Pulse;
  place: PlaceDetails;
  towns: Found<TownRow>;
  compare: { then: Totals; now: Totals; newLeaders: number };
  person: PersonDetails;
  events: EventInfo[];
  event: EventInfo[];
  series: MonthlySeries;
  summary: Record<SummaryName, Told> & Partial<Record<EconomySummary, Told>> & { money?: Money };
  economy: EconomyDetails;
  budget: BudgetDetails;
  bank: BankDetails;
  trade: TradeDetails;
  companies: CompaniesDetails;
  society: SocietyDetails;
  services: ServicesDetails;
  safety: SafetyDetails;
  migration: MigrationDetails;
  indicator: IndicatorDetails;
  past: Day;
  search: SearchResult;
}
