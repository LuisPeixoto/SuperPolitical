/** What the engine says about other countries, forces and energy. The shapes are the ones of crates/sp-session/src/affairs.rs. */
import type { Named } from "./elections.ts";
import type { CompanyInfo, Day, EventInfo, PersonCard, PlaceName } from "./types.ts";

type Numbered = Named & { number: number };
type Noted = Numbered & { notePt: string; noteEn: string };
export interface Clause extends Noted {
  kinds: string[];
  gives: number;
  gets: number;
  sector: string;
}
export interface MotionRule extends Noted {
  position: number[];
  force: boolean;
}
export interface OrganizationRule extends Numbered {
  shortPt: string;
  shortEn: string;
  rule: "twoThirds" | "consensus" | "qualified" | "weighted";
  veto: string[];
  motions: string[];
}
export interface WorldRules {
  goals: Named[];
  treaties: Numbered[];
  clauses: Clause[];
  motions: MotionRule[];
  disputes: (Noted & { icon: string })[];
  conflicts: (Numbered & { countries: number; icon: string })[];
  orders: (Named & { notePt: string; noteEn: string; hits: number; loses: number; support: number })[];
  programs: (Numbered & { force: number; months: number; cost: number })[];
  sources: (Named & { carbon: number; price: number; tone: string; build: number; months: number })[];
  resources: (Named & { unit: string; price: number; cost: number })[];
  organizations: OrganizationRule[];
}

/** Where a pin goes, in degrees. */
export type At = [number, number] | null;
export interface TieFlags {
  embassy: boolean;
  broken: boolean;
  expelled: boolean;
  tariff: boolean;
  war: boolean;
  sanction: boolean;
  embargo: boolean;
  sanctioned: boolean;
  embargoed: boolean;
}
export interface RelationLine {
  place: PlaceName;
  trust: number;
  tension: number;
  trade: number;
  near: number;
  /** 0 at war, 1 broken or punished, 2 tense, 3 neutral, 4 partner, 5 ally. */
  standing: number;
  treaties: number;
  flags: TieFlags;
  power: number;
}
export interface TreatyInfo {
  number: number;
  kind: number;
  with: PlaceName;
  since: Day;
  until: Day;
  ended: Day | null;
  event: number;
  clauses: { clause: number; mine: boolean }[];
}
export interface MinisterInfo {
  person: PersonCard;
  loyalty: number;
  skill: number;
  party: number | null;
}
export interface DisputeInfo {
  number: number;
  kind: number;
  sides: [PlaceName, PlaceName];
  inside: boolean;
  region: PlaceName | null;
  tension: number;
  since: Day;
  /** 0 quiet, 1 tense, 2 close to a fight and 3 fighting. */
  risk: number;
  mediator: PlaceName | null;
  talks: number;
  conflict: number | null;
  ended: Day | null;
  chain: number[];
  at: At;
}
export interface ConflictLine {
  number: number;
  kind: number;
  sides: [PlaceName | null, PlaceName | null];
  allies: [PlaceName[], PlaceName[]];
  place: PlaceName;
  since: Day;
  phase: number;
  until: Day | null;
  ended: Day | null;
  outcome: number;
  dead: number;
  deadOf: [number, number, number];
  refugees: number;
  region: PlaceName | null;
  dispute: number;
  at: At;
}
export interface VisitInfo {
  number: number;
  kind: number;
  with: PlaceName;
  bloc: number;
  topic: number;
  day: Day;
  state: number;
  result: number;
}
export interface RequestInfo {
  number: number;
  kind: number;
  from: PlaceName;
  due: Day;
  money: number | null;
  region: PlaceName | null;
  mission: number | null;
}
export interface TableLine {
  number: number;
  kind: number;
  with: PlaceName;
  state: number;
  round?: number;
}
export interface RelationsDetails {
  place: PlaceName;
  countries: RelationLine[];
  leaders: {
    place: PlaceName;
    person: PersonCard | null;
    trust: number;
    wish: string;
    called: boolean;
    broken: boolean;
  }[];
  embassies: number;
  goals: number[];
  regime: number;
  minister: MinisterInfo | null;
  loans: {
    number: number;
    gave: boolean;
    with: PlaceName;
    amount: number;
    left: number;
    late: number;
    conditions: boolean;
  }[];
  treaties: TreatyInfo[];
  disputes: DisputeInfo[];
  help: number[];
  desk: {
    word: number;
    visits: VisitInfo[];
    ambassadors: { place: PlaceName; person: PersonCard; grip: number; favour: boolean; since: Day }[];
    requests: RequestInfo[];
    tables: TableLine[];
  } | null;
}
export interface TieDetails {
  place: PlaceName;
  other: PlaceName;
  head: PersonCard | null;
  trust: number;
  tension: number;
  trade: number;
  standing: number;
  flags: TieFlags;
  wish: string;
  goals: number[];
  power: number;
  regime: number;
  treaties: TreatyInfo[];
  dispute: DisputeInfo | null;
  together: number[];
  events: EventInfo[];
}
export interface TableDetails {
  number: number;
  kind: number;
  with: PlaceName;
  head: PersonCard | null;
  round: number;
  patience: number;
  since: Day;
  state: number;
  clauses: { clause: number; giver: number; on: boolean; points: number; theirs: number }[];
  chance: number;
  doubt: number;
  /** What they win, trust, who presses them and how long it took. */
  parts: [number, number, number, number];
  points: [number, number];
  /** What they never give and what the country of the player does not accept. */
  lines: [number[], number[]];
  sectors: [string, number][];
  trust: number;
  goals: number[];
  trade: number;
  minister: MinisterInfo | null;
  power: number;
}
export interface NegotiationDetails {
  place: PlaceName;
  head: PersonCard | null;
  power: number;
  word: number;
  support: number;
  minister: MinisterInfo | null;
  treasurer: MinisterInfo | null;
  ambassador: { person: PersonCard; grip: number } | null;
  table: TableDetails | null;
  tables: TableLine[];
  partners: { place: PlaceName; trust: number; has: number[]; goal: number }[];
  past: EventInfo[];
}
export interface MotionLine {
  number: number;
  bloc: number;
  kind: number;
  by: PlaceName;
  about: PlaceName | null;
  since: Day;
  due: Day;
  votes: [number, number, number];
  needed: number;
  passes: boolean;
  open: boolean;
  stopped: PlaceName | null;
  mine: number;
  softer: number;
  event: number;
}
export interface MissionInfo {
  number: number;
  bloc: number;
  place: PlaceName;
  conflict: number;
  people: number;
  countries: number;
  monthly: number;
  since: Day;
  until: Day;
  dead: number;
  hold: number;
  mine: number | null;
}
export interface OrganizationsDetails {
  place: PlaceName;
  list: {
    number: number;
    members: number;
    inside: boolean;
    chair: boolean;
    influence: number;
    share: number;
    open: number;
    quota: number;
  }[];
  bloc: number;
  members: PlaceName[];
  chair: PlaceName;
  money: number;
  motions: MotionLine[];
  motion:
    | (MotionLine & {
        stands: [number, number, number][];
        close: { place: PlaceName; wants: string; points: number; gain: number; turns: boolean; weight: number }[];
      })
    | null;
  about: { place: PlaceName; conflict: number; kind: number; dead: number }[];
  minister: MinisterInfo | null;
  missions: MissionInfo[];
  friends: number;
}
export interface ForcesDetails {
  /** The code of the money of the country. */
  coin: string;
  place: PlaceName;
  active: [number, number, number];
  ready: [number, number, number];
  modern: [number, number, number];
  reserve: number;
  service: number;
  recruits: number;
  daysToCall: number;
  called: number;
  guard: number;
  money: number;
  share: number;
  war: number;
  split: { wages: number; use: number; equipment: number };
  equipment: number;
  free: number;
  industry: number;
  compared: { place: PlaceName; power: number }[];
  programs: { kind: number; done: number; late: number; ready: Day; since: Day }[];
  bases: { place: PlaceName; branch: number; at: At; region: number }[];
  minister: MinisterInfo | null;
  commanders: { person: PersonCard; loyal: number }[] | null;
  conflicts: ConflictLine[];
  cost: number;
  missions: MissionInfo[];
}
export type DisputeLine = DisputeInfo & { fight: ConflictLine | null };
export interface ControlInfo {
  region: PlaceName;
  from: PlaceName;
  by: PlaceName | null;
  name: string;
  since: Day;
  accepted: number;
  mine: boolean;
}
export interface ConflictsDetails {
  place: PlaceName;
  list: DisputeLine[];
  shown:
    | (DisputeLine & {
        mine: boolean;
        ways: {
          friends: number;
          share: number | null;
          mediator: PlaceName | null;
          trusted: boolean;
          force: number | null;
        };
      })
    | null;
  story: EventInfo[];
  missions: MissionInfo[];
  controls: ControlInfo[];
  ended: ConflictLine[];
}
export interface FrontInfo {
  region: PlaceName;
  held: number;
  orders: [number, number];
  dead: number;
  moved: number;
  people: number;
  at: At;
  odds: number[];
}
export interface ConflictDetails {
  place: PlaceName;
  conflict:
    | (ConflictLine & {
        fronts: FrontInfo[];
        held: number;
        /** Which side is the country of the player. */
        mine: number | null;
        people: [number, number];
        strength: [number, number];
        support: [number, number];
        cost: [number | null, number | null];
        daily: number | null;
        coin: string;
        ruined: number;
        forces: ({ active: number[]; ready: number[]; modern: number[]; reserve: number } | null)[];
        past: number[];
        mediator: PlaceName | null;
        talks: number;
        cause: DisputeInfo | null;
        votes: MotionLine[];
        mission: MissionInfo | null;
        ways: { truce: number | null; peace: number[] } | null;
        /** What the player could still do by force: 1 a war, 8 a blockade. */
        force: number | null;
      })
    | null;
  others?: ConflictLine[];
}
export interface PlantInfo {
  number: number;
  source: number;
  region: PlaceName;
  power: number;
  ready: Day;
  price: number;
  at: At;
}
export interface EnergyDetails {
  coin: string;
  place: PlaceName;
  known: boolean;
  /** In megawatts. */
  all: number;
  power: number[];
  mix: number[];
  clean: number;
  carbon: number;
  need: number;
  margin: number;
  risk: number;
  short: number;
  water: number;
  /** Water and margin of the last months, the oldest first. */
  past: [number, number][];
  resources: {
    resource: number;
    left: number;
    taken: number;
    price: number;
    cost: number;
    until: number | null;
    share: number;
    owner: CompanyInfo | null;
  }[];
  plants: PlantInfo[];
  projects: PlantInfo[];
  places: { source: number; region: PlaceName; at: At; power: number }[];
  choices: [number, number, number];
  /** What the country makes in a year. */
  product: number;
  prices: { fuel: number; scarce: number };
  costs: { fuel: number; sun: number; carbon: number };
}
export interface ChangesDetails {
  list: {
    /** 0 a regime, 1 a border, 2 a group. */
    kind: number;
    place: PlaceName;
    what: number;
    before: number;
    day: Day;
    event: number;
    region: PlaceName | null;
    by: PlaceName | null;
  }[];
  juntas: { place: PlaceName; since: Day; until: Day | null }[];
  controls: [number, number | null][];
  members: { number: number; count: number }[];
}
export interface DoorsInfo {
  /** Border, refuge, naturalization and attracting professionals, from 0 to 100. */
  doors: [number, number, number, number];
  refugees: number;
  open: number;
  running: { place: PlaceName; people: number }[];
  crises: { place: PlaceName; people: number; kind: number; number: number }[];
}
export interface DealsInfo {
  treaties: TreatyInfo[];
  tables: TableLine[] | null;
  disputes: DisputeInfo[];
  hard: { place: PlaceName; given: boolean; taken: boolean; embargo: boolean }[];
}

export type Move =
  | { world: "visit"; country: number; topic: number; host: boolean }
  | { world: "prepare"; visit: number }
  | { world: "call" | "lift" | "expel" | "break" | "restore"; country: number }
  | { world: "ambassador"; country: number; favour: boolean }
  | { world: "aid" | "ask"; country: number; size: number }
  | { world: "lend"; country: number; size: number; conditions: boolean }
  | { world: "sanction"; country: number; embargo: boolean }
  | { world: "table"; country: number; kind: number }
  | { world: "clause"; table: number; clause: number; giver: number; on: boolean }
  | { world: "offer" | "more" | "leave"; table: number }
  | { world: "denounce"; treaty: number }
  | { world: "motion"; bloc: number; kind: number; about: number | null }
  | { world: "campaign"; motion: number; country: number }
  | { world: "soften"; motion: number }
  | { world: "ballot"; motion: number; vote: number }
  | { world: "enter" | "exit"; bloc: number }
  | { world: "reply"; request: number; yes: boolean }
  | { world: "equipment"; share: number }
  | { world: "service"; level: number }
  | { world: "program" | "cancel"; kind: number }
  | { world: "mobilize"; people: number }
  | { world: "dispute"; dispute: number; how: number }
  | { world: "mediate" | "war"; dispute: number }
  | { world: "order"; conflict: number; region: number; order: number }
  | { world: "truce"; conflict: number }
  | { world: "peace"; conflict: number; terms: number }
  | { world: "troops"; mission: number; people: number }
  | { world: "recognize"; region: number; yes: boolean }
  | { world: "energy"; which: number; value: number }
  | { world: "plant"; source: number; power: number }
  | { world: "door"; which: number; value: number };

export interface AffairQuestions {
  worldRules: Record<string, never>;
  relations: { country: number };
  tie: { country: number; other: number };
  negotiation: { country: number; number: number | null };
  organizations: { country: number; bloc: number; motion: number | null };
  forces: { country: number };
  conflicts: { country: number; number: number | null };
  conflict: { country: number; number: number | null };
  energy: { country: number };
  changes: Record<string, never>;
  deal: Move;
}
export interface AffairAnswers {
  worldRules: WorldRules;
  relations: RelationsDetails;
  tie: TieDetails;
  negotiation: NegotiationDetails;
  organizations: OrganizationsDetails;
  forces: ForcesDetails;
  conflicts: ConflictsDetails;
  conflict: ConflictDetails;
  energy: EnergyDetails;
  changes: ChangesDetails;
  deal: { event?: number; refused?: string };
}
