/** What the engine says about votes, campaigns and causes. The shapes are the ones of crates/sp-session/src/elections.rs. */
import type { CourtInfo } from "./institutions.ts";
import type { Day, IndicatorName, PersonCard, PlaceName } from "./types.ts";

export interface Named {
  id: string;
  pt: string;
  en: string;
}
export interface Reply {
  kind: "honest" | "attack" | "dodge" | "technical";
  pt: string;
  en: string;
  notePt: string;
  noteEn: string;
  moods: Record<string, number>;
  base: number;
  risk: number;
}
export interface Question {
  number: number;
  id: string;
  topic: string;
  office: number;
  pt: string;
  en: string;
  answers: Reply[];
}
export interface Cause extends Named {
  number: number;
  notePt: string;
  noteEn: string;
  crowd: string;
  force: string;
  icon: string;
  law: string;
}
export interface ElectionRules {
  tones: (Named & { risk: number })[];
  roles: Named[];
  stops: (Named & { moods: Record<string, number>; near: number; money: number; tired: number })[];
  promises: (Named & { moods: Record<string, number>; law: string; topic: string })[];
  channels: Named[];
  institutes: (Named & { sample: number; bias: number })[];
  press: (Named & { stance: number })[];
  questions: Question[];
  causes: Cause[];
}

export interface CandidateInfo {
  at: number;
  person: PersonCard;
  party: number | null;
  kind: number | null;
  you: boolean;
  economy: number;
  customs: number;
  fame: number;
  holds: boolean;
  spent: number;
  inside: boolean;
}
export interface PollInfo {
  day: Day;
  institute: number;
  sample: number;
  shares: number[];
  undecided: number;
  margin: number;
}
export interface RaceLine {
  number: number;
  /** 0 the head, 2 a region, 3 a city, and 4 to 7 the seats of a list. */
  seat: number;
  place: PlaceName;
  day: Day;
  next: Day;
  starts: Day;
  open: boolean;
  you: number | null;
  winner: PersonCard | null;
  yours: boolean;
}
export interface RoundInfo {
  day: Day;
  runners: number[];
  votes: number[];
  blank: number;
  absent: number;
  shares: number[];
  blankShare: number;
  absentShare: number;
  regions: { place: PlaceName; votes: number; best: number; shares: number[] }[];
  /** How much was counted and the share of each runner, in thousandths, from the first boxes to the last. */
  line: number[][];
  crowds: number[][];
  towns: { place: PlaceName; best: number; share: number; people: number }[];
  counted: number;
}
export interface RaceDetails extends RaceLine {
  candidates: CandidateInfo[];
  polls: PollInfo[];
  rounds: RoundInfo[];
  best: number | null;
  mine: { votes: number; rank: number; won: number; seats: number } | null;
  allies: number[];
  recount: boolean | null;
  moves: { from: number; to: [number, number][]; blank: number } | null;
  house: { seats: number[]; quota: number; regions: number } | null;
  parties: number[];
  system: {
    head: string;
    house: "proportional" | "majority" | "mixed";
    turnout: number;
    duty: boolean;
    threshold: number;
  };
  event: number;
}
export interface VoteDetails {
  place: PlaceName;
  races: RaceLine[];
  race: RaceDetails | null;
}

export type SliceName = "income" | "age" | "school" | "region" | "work";
export interface ElectorateDetails {
  place: PlaceName;
  voters: number;
  towns: number;
  seat: number;
  real: boolean;
  race: number;
  rows: {
    id: number | PlaceName;
    people: number;
    shares: number[];
    mood: number;
    promise: number | null;
    crowd: number;
  }[];
  shown: CandidateInfo[];
  why: { id: "ideas" | "life" | "fame" | "campaign" | "party"; weight: number }[];
  whyNot: { id: "ideas" | "life" | "fame" | "campaign"; weight: number }[];
  turnout: { crowd: number; turnout: number; people: number }[];
  trust: number;
  polls: PollInfo[];
  voter: {
    given: string;
    family: string;
    female: boolean;
    age: number;
    looks: number[];
    crowd: number;
    town: PlaceName;
    income: number;
    choice: number;
    sure: number;
    why: "ideas" | "life" | "fame" | "campaign";
    promise: number;
    profession: number;
  } | null;
}

export interface NameInfo {
  body: number;
  person: PersonCard;
  party: number | null;
  skill: number;
  honesty: number;
  loyalty: number;
  profession: number;
  beliefs: number[];
}
export interface SaidInfo {
  question: number;
  choice: number;
  right: boolean;
  points: number;
}
export interface FoundingInfo {
  name: string;
  short: string;
  motto: string;
  symbol: number;
  color: number;
  economy: number;
  customs: number;
  flags: number[];
  monthly: number;
  monthlyCents: number;
  signed: number;
  needed: number;
  since: Day;
}
export interface LadderStep {
  seat: number;
  id: string;
  place: PlaceName;
  known: number;
  asks: number;
  least: number;
  vote: Day | null;
  limit: number;
  now: boolean;
  refused: string | null;
  held: { won: boolean; from: Day } | null;
}
export interface HeldInfo {
  seat: number;
  place: PlaceName;
  from: Day;
  to: Day | null;
  votes: number;
  won: boolean;
}
export interface CareerDetails {
  person: PersonCard;
  country: number;
  home: PlaceName;
  town: number;
  regions: { place: PlaceName; known: number }[];
  opinion: number[];
  party: number | null;
  leads: boolean;
  hold: number;
  joined: Day;
  strength: number;
  savings: number;
  savingsCents: number;
  /** How much a cent of the engine is in the money of the country. */
  each: number;
  ladder: LadderStep[];
  held: HeldInfo[];
  court: CourtInfo | null;
  fall: {
    kind: number;
    seat: number;
    place: PlaceName;
    day: Day;
    event: number;
    race: number | null;
    seen: boolean;
  } | null;
  transition: {
    race: number;
    seat: number;
    starts: Day;
    leaves: PersonCard | null;
    names: NameInfo[];
    picks: NameInfo[];
    first: number[];
    helps: number;
    asked: number;
    share: number | null;
    rounds: number | null;
  } | null;
  promised: number[];
  judged: Day | null;
  founding: FoundingInfo | null;
  founded: FoundingInfo | null;
  press: {
    day: Day;
    questions: number[];
    said: SaidInfo[];
    tension: number;
    done: boolean;
    journalists: PersonCard[];
  } | null;
  wage: number;
  partyNeeds: { signatures: number; cost: number; each: number };
  campaign: number | null;
  led: number | null;
}
export interface DebateInfo {
  day: Day;
  questions: number[];
  done: boolean;
  calm: number;
  line: number[][];
  said: SaidInfo[];
}
export interface CampaignDetails {
  race: number;
  seat: number;
  place: PlaceName;
  day: Day;
  runoff: boolean;
  since: Day;
  tone: number;
  color: number;
  slogan: string;
  vice: { person: PersonCard; party: number | null } | null;
  partners: { person: PersonCard; party: number; kind: number; liked: number }[];
  team: ({ person: PersonCard; skill: number } | null)[];
  names: NameInfo[];
  promises: number[];
  split: [number, number, number, number];
  cash: number;
  raised: [number, number, number, number];
  spent: number;
  limit: number;
  fined: number;
  hidden: boolean;
  offers: { number: number; kind: number; amount: number; legal: boolean; until: Day }[];
  agenda: { day: Day; kind: number; place: PlaceName }[];
  auto: boolean;
  tired: number;
  push: number[];
  debates: DebateInfo[];
  share: number;
  rival: number | null;
  rivalShare: number | null;
  against: number;
  regions: { region: number; place: PlaceName; voters: number; you: number; rival: number | null; effort: number }[];
  knows: number[];
  helps: number;
  asks: number;
  poll: Day | null;
}
export interface MovementInfo {
  number: number;
  cause: number;
  name: string;
  strength: number;
  people: number;
  stage: number;
  since: Day;
  bond: number;
  led: boolean;
  event: number;
  close: number | null;
  reason: number;
}
export interface MovementsDetails {
  place: PlaceName;
  movements: MovementInfo[];
  causes: { number: number; reason: number; taken: boolean }[];
  crowds: { region: number; place: PlaceName; none: number; all: number }[];
  trust: number;
  governs: boolean;
  mine: boolean;
}

export const reportNames = [
  "economic",
  "fiscal",
  "political",
  "electoral",
  "demographic",
  "social",
  "military",
  "diplomatic",
  "business",
  "environmental",
  "infrastructure",
] as const;
export type ReportName = (typeof reportNames)[number];
export interface ReportDetails {
  place: PlaceName;
  from: Day;
  to: Day;
  lead: IndicatorName;
  hundred: boolean;
  lines: { place: PlaceName; values: number[] }[];
  ranking: { name: IndicatorName; value: number; position: number; moved: number }[];
  among: number;
  pair: { x: IndicatorName; y: IndicatorName; together: number; points: [number, number, number][] };
  governments: { person: PersonCard | null; from: Day; to: Day; changes: number[] }[];
  shown: IndicatorName[];
  trends: { name: IndicatorName; line: number[]; way: -1 | 0 | 1; hurts: boolean }[];
}

export type Step =
  | { do: "run"; office: string }
  | { do: "withdraw" | "poll" | "contest" | "leave" | "lead" | "press" | "endPress" | "askMore" | "resign" | "seen" }
  | { do: "style"; tone: number; color: number }
  | { do: "slogan"; text: string }
  | { do: "names"; role: number }
  | { do: "hire"; role: number; person: number }
  | { do: "vice"; person: number }
  | { do: "promise"; at: number; on: boolean }
  | { do: "split"; shares: number[] }
  | { do: "plan"; day: Day; kind: number; region: number }
  | { do: "unplan"; day: Day; kind: number }
  | { do: "auto"; on: boolean }
  | { do: "effort"; region: number; level: number }
  | { do: "donation"; offer: number; yes: boolean }
  | { do: "debate" | "reply"; choice: number }
  | { do: "ally"; candidate: number }
  | { do: "join"; party: number }
  | {
      do: "found";
      name: string;
      short: string;
      motto: string;
      symbol: number;
      color: number;
      economy: number;
      customs: number;
      flags: number[];
      monthly: number;
    }
  | { do: "street"; monthly: number }
  | { do: "movement"; number: number; how: number }
  | { do: "create"; cause: number; name: string }
  | { do: "rally"; number: number; region: number; money: number }
  | { do: "lookFor"; body: number }
  | { do: "pick"; body: number; person: number }
  | { do: "priority"; law: number; on: boolean };

export interface ElectionQuestions {
  electionRules: Record<string, never>;
  vote: { country: number; race?: number | null };
  electorate: { country: number; by: SliceName; voter?: number };
  career: Record<string, never>;
  campaign: Record<string, never>;
  movements: { country: number };
  report: { kind: ReportName; country: number; others?: number[]; months?: number };
  step: Step;
}
export interface ElectionAnswers {
  electionRules: ElectionRules;
  vote: VoteDetails;
  electorate: ElectorateDetails;
  career: CareerDetails;
  campaign: CampaignDetails | null;
  movements: MovementsDetails;
  report: ReportDetails;
  step: { event?: number; refused?: string };
}
