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
  day?: Day;
  /** Days for each second. */
  speed?: number;
  advancing?: boolean;
  stoppedBy?: number | null;
  news?: number[];
  saved?: Day;
  problem?: string | null;
  /** Microseconds of a day. */
  cost?: number;
  past?: Day | null;
  creating?: number;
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
  leader: Leader | null;
  above?: (Leader | null)[];
  calendar: Partial<Record<"head" | "legislature" | "region" | "town", VoteRule>>;
  capital?: string | null;
  standing?: 0 | 1 | 2;
  continent?: string;
  changes?: { births: number; deaths: number };
  divisions?: { regions?: number; towns: number };
  code?: string;
  places?: { count: number; largest: [string, number, number, number][] };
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
  /** 1 the world began, 2 election, 3 took office, 4 died, 5 fiscal year, 6 parliament. */
  kind: 1 | 2 | 3 | 4 | 5 | 6;
  place: PlaceName | null;
  person: PersonCard | null;
  left: PersonCard | null;
  /** 0 head of the country, 1 parliament, 2 regions, 3 municipalities. */
  tier: number | null;
  offices: number | null;
  age: number | null;
  causes: number[];
}
export type Subject = "elections" | "offices" | "deaths" | "years" | "parliaments";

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
  problem?: string;
  about?: {
    mode?: "career" | "observer";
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
type Totals = Record<"day" | "people" | "children" | "old" | "births" | "deaths", number>;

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

export interface Stops {
  elections: boolean;
  leaders: boolean;
  deaths: boolean;
  mine: boolean;
  country: number | null;
}
export type Step = "day" | "week" | "month" | "year";
export type LayerName = "economy" | "demographics" | "elections" | "social" | "infrastructure";

type Nothing = Record<string, never>;
export interface Questions {
  contract: Nothing;
  data: Nothing;
  names: { west: number; south: number; east: number; north: number; limit: number };
  town: { id: number };
  cities: { text: string; limit: number };
  games: Nothing;
  create: { seed: string; start: Day; player: Character | null; forward: boolean };
  invent: { country: number; number: number; female: boolean | null };
  open: { id: string };
  close: Nothing;
  save: Nothing;
  delete: { id: string };
  branch: { id: string; day: Day | null };
  check: Nothing;
  copies: Nothing;
  pulse: Nothing;
  clock: { speed?: number; advance?: Step; stops?: Stops };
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
  past: { day: Day | null };
  search: { text: string; limit: number };
}
export type Asked = keyof Questions;
export interface Answers {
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
  summary: Record<SummaryName, { value: number; change: number | null; trend: number[] }>;
  past: Day;
  search: SearchResult;
}
