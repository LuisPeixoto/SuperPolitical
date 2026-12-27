import type { Tone } from "../ui/types.ts";

export interface HeaderFigure {
  label: string;
  value: string;
  change?: string;
  tone: Tone;
  trend: readonly number[];
  /** Always in sight, however narrow the window: GDP, inflation, unemployment and popularity. */
  essential?: boolean;
  /** Opens the number. */
  href?: string;
}

export interface Area {
  id: string;
  label: string;
  icon: string;
  href: string;
}

export interface Section {
  label: string;
  href: string;
}

/** The areas of the rail that exist today. */
export type AreaName =
  | "desk"
  | "people"
  | "more"
  | "world"
  | "government"
  | "politics"
  | "economy"
  | "society"
  | "business"
  | "diplomacy"
  | "defense"
  | "news"
  | "character"
  | "statistics"
  | "settings";
