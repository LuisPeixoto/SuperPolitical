import type { Named } from "../engine/elections.ts";
import type { ConflictLine, DisputeInfo } from "../engine/affairs.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { game } from "../stores/game.svelte.ts";
import { world } from "../stores/world.svelte.ts";
import type { Tone } from "../ui/types.ts";

type Words = Pick<Named, "pt" | "en">;
/** A text of the rules of the world in the language of the player. */
export const said = (one: Words | undefined): string => (one ? (i18n.language === "pt-BR" ? one.pt : one.en) : "");
export const noteOf = (one: { notePt: string; noteEn: string } | undefined): string =>
  one ? (i18n.language === "pt-BR" ? one.notePt : one.noteEn) : "";
const numbered = <T extends { number: number }>(list: readonly T[] | undefined, number: number | null) =>
  list?.find((one) => one.number === number);

export const clauseOf = (number: number) => numbered(world.rules?.clauses, number);
export const motionOf = (number: number | null) => numbered(world.rules?.motions, number);
export const disputeOf = (number: number | null) => numbered(world.rules?.disputes, number);
export const conflictOf = (number: number | null) => numbered(world.rules?.conflicts, number);
export const programOf = (number: number) => numbered(world.rules?.programs, number);
export const treatyOf = (number: number | null) => numbered(world.rules?.treaties, number);
export const goalOf = (at: number | undefined) => said(world.rules?.goals[at ?? 0]);
export const sourceOf = (at: number) => world.rules?.sources[at];
export const blocOf = (number: number | null) => numbered(world.rules?.organizations, number);
export function blocName(number: number | null): string {
  const one = blocOf(number);
  return one ? (i18n.language === "pt-BR" ? one.shortPt : one.shortEn) : "";
}

/** From at war to ally. */
export const standingTones: readonly Tone[] = ["critical", "party-2", "warning", "off", "party-1", "positive"];
export const riskTones: readonly Tone[] = ["muted", "warning", "warning", "critical"];
/** Good when it is high. */
export const levelTone = (value: number): Tone => (value >= 60 ? "positive" : value >= 38 ? "warning" : "critical");
export const branchTones: readonly Tone[] = ["positive", "party-2", "party-1"];
export const branchIcons = ["military", "defense", "trade"] as const;

/** Where a dispute or a conflict is, by its region or by its countries. */
export function where(one: DisputeInfo | ConflictLine): string {
  if (one.region) return `${one.region.name}, ${game.countryName(one.region.country ?? 0)}`;
  const names = one.sides.flatMap((side) => (side ? [game.name(side)] : []));
  return [...new Set(names)].join(` ${i18n.m.affairs.and} `);
}

/** Who is in it, one against the other. */
export function versus(one: ConflictLine): string {
  const m = i18n.m.affairs.conflict;
  const [first, second] = one.sides;
  return `${first ? game.name(first) : m.group} ${m.against} ${second ? game.name(second) : m.group}`;
}
