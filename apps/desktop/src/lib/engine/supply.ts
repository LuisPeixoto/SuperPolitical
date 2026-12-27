/** What the engine says about what people buy every day and about the State behind the counter. The shapes are the ones of crates/sp-session/src/supply.rs. */
import type { Passerby } from "./story.ts";
import type { Day } from "./types.ts";

export type ChainName = "bread" | "meat" | "fuel" | "medicine";
export interface ChainInfo {
  id: ChainName;
  /** Against the other prices; 100 is as on the first day. */
  price: number;
  nominal: number;
  past: number[];
  /** Days that the country can go on with what is stored. */
  stock: number;
  /** Out of a hundred, how many go home without it. */
  shortage: number;
  since: number | null;
  purse: number;
  /** Points each cause puts in the price. */
  causes: { cause: number; by: number }[];
  /** Field, mill, maker and shop. */
  links: { owner: number; margin: number; power: number }[];
  measures: { how: number; months: number }[];
}
export interface SupplyInfo {
  chains: ChainInfo[];
  capacity: number;
  morale: number;
  fear: number;
  evasion: number;
  informal: number;
  shadow: number;
  bet: { area: number; months: number } | null;
  bets: number;
  /** Whether the player governs a place of this country, and whether it is the whole of it. */
  governs: boolean;
  nation: boolean;
}
export interface FamilyInfo {
  head: Passerby;
  other: Passerby;
  trade: number;
  works: boolean;
  school: boolean;
  children: number[];
  /** Out of the average wage. */
  income: number;
  costs: number;
  table: number;
  view: number;
  notes: { day: Day; kind: number }[];
}
export type SupplyOrder =
  | { supply: "measure"; chain: number; how: number }
  | { supply: "staff"; how: number }
  | { supply: "inspect" }
  | { supply: "shadow"; how: number }
  | { supply: "bet"; area: number }
  | { supply: "own"; chain: number; link: number; how: number };

export interface SupplyQuestions {
  supply: { country: number };
  families: Record<string, never>;
  provide: SupplyOrder;
}
export interface SupplyAnswers {
  supply: SupplyInfo | null;
  families: FamilyInfo[] | null;
  provide: { event?: number; refused?: string };
}
