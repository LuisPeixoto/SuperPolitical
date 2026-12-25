import type { ColorName } from "../tokens.ts";

/** The colours a component may take. Surfaces and lines are not among them. */
export type Tone = Extract<
  ColorName,
  | "you"
  | "positive"
  | "warning"
  | "critical"
  | "party-1"
  | "party-2"
  | "party-3"
  | "undecided"
  | "ink"
  | "body"
  | "muted"
  | "off"
>;
export const tone = (name: Tone | undefined, fallback: Tone = "ink") => `var(--${name ?? fallback})`;

export interface Option<T extends string = string> {
  value: T;
  label: string;
}

export interface Part {
  value: number;
  tone: Tone;
  label?: string;
}

let last = 0;
/** An id that is unique in the page, to tie a label to its field. */
export const uid = (prefix: string) => `${prefix}-${(last += 1)}`;
