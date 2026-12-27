import type { CandidateInfo, ElectorateDetails, Named, PollInfo, SliceName } from "../engine/elections.ts";
import type { PlaceName } from "../engine/types.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { game } from "../stores/game.svelte.ts";
import { race } from "../stores/race.svelte.ts";
import type { Tone } from "../ui/types.ts";

/** A text of the rules of campaigns in the language of the player. */
export const told = (one: Pick<Named, "pt" | "en"> | undefined): string =>
  one ? (i18n.language === "pt-BR" ? one.pt : one.en) : "";

/** The colours of candidates: the player is always orange, and each of the others keeps the same one on every chart. */
const rivals: Tone[] = ["party-1", "party-2", "warning", "positive", "critical", "party-3", "muted"];
export function candidateTone(candidates: readonly CandidateInfo[], at: number): Tone {
  if (candidates.find((one) => one.at === at)?.you) return "you";
  const others = candidates.filter((one) => !one.you).map((one) => one.at);
  return rivals[others.indexOf(at) % rivals.length] ?? "muted";
}

/** The name of a part of the voters. */
export function sliceName(by: SliceName, id: number | PlaceName): string {
  if (typeof id !== "number") return game.name(id);
  const m = i18n.m.votes.race;
  const names = { income: m.income, age: m.ages, school: m.schools, work: i18n.m.lists.groups, region: [] }[by];
  return names[id] ?? "";
}

/** The polls that everybody sees, a line for each candidate, from the oldest. */
export function pollLines(polls: readonly PollInfo[], count: number): number[][] {
  return Array.from({ length: count }, (_, at) => polls.map((poll) => poll.shares[at] ?? 0));
}

export function biasOf(institute: number): [string, Tone] {
  const m = i18n.m.votes.electorate;
  const rule = race.rules?.institutes[institute];
  if (!rule || institute === (race.rules?.institutes.length ?? 0) - 1) return [m.own, "you"];
  if (rule.bias > 5) return [m.proGovernment, "warning"];
  return rule.bias < -5 ? [m.proOpposition, "warning"] : [m.neutral, "positive"];
}

export const first = (voter: NonNullable<ElectorateDetails["voter"]>): string => `${voter.given} ${voter.family}`;

/** Points of a mood, all the crowds together. */
export const meanOf = (moods: Record<string, number>): number =>
  Object.values(moods).reduce((sum, points) => sum + points, 0) / 8;
export const crowdOf = ["formal", "informal", "servant", "owner", "farmer", "retired", "student", "idle"];
/** The two crowds a text pleases the most. */
export function pleases(moods: Record<string, number>): string {
  const best = Object.entries(moods)
    .filter(([, points]) => points > 0)
    .sort((a, b) => b[1] - a[1])
    .slice(0, 2);
  return best.map(([crowd]) => i18n.m.lists.groups[crowdOf.indexOf(crowd)]).join(", ");
}
