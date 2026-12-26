import type { EffectInfo, LawParameter, PartyInfo, TallyInfo } from "../engine/government.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { format } from "../stores/game.svelte.ts";
import type { Part, Tone } from "../ui/types.ts";

/** The value of a parameter with its unit. The rules count in thousandths. */
export function parameterText(parameter: LawParameter, value: number): string {
  const f = format();
  const digits = parameter.step % 1000 ? 1 : 0;
  const units = i18n.m.measures as Record<string, string>;
  return fill(units[parameter.unit] ?? "{value}", { value: f.number(value / 1000, digits) });
}

/**
 * The colour of a party in every chart of the parliament. Greens and white govern, grey is a small party without a side, and
 * each other colour is a wing: blue for the market, yellow for tradition, purple for the rest.
 */
export function partyTone(party: PartyInfo): Tone {
  if (party.head) return "positive";
  if (party.inside) return party.kind % 2 ? "party-3" : "ink";
  if (party.bond >= 45 && party.liked < 5) return "undecided";
  if (party.economy >= 55 && party.economy >= party.customs) return "party-1";
  return party.customs >= 55 ? "warning" : "party-2";
}

export const sideOf = (party: PartyInfo): "head" | "inside" | "open" | "out" =>
  party.head ? "head" : party.inside ? "inside" : party.bond >= 45 ? "open" : "out";
export const sideTone: Record<ReturnType<typeof sideOf>, Tone> = {
  head: "positive",
  inside: "positive",
  open: "muted",
  out: "critical",
};

/** The seats of a house from the left wing to the right one, with who governs together. */
export function seatsOf(parties: readonly PartyInfo[], house: 0 | 1): Part[] {
  const order = { head: 0, inside: 1, open: 2, out: 3 };
  return [...parties]
    .filter((party) => party.seats[house] > 0)
    .sort((a, b) => order[sideOf(a)] - order[sideOf(b)] || a.economy - b.economy)
    .map((party) => ({ value: party.seats[house], tone: partyTone(party) }));
}

/** From the left (0) to the right (4). */
export const spectrum = (party: { economy: number; customs: number }): number => {
  const place = party.economy * 0.65 + party.customs * 0.35;
  return place < 30 ? 0 : place < 44 ? 1 : place < 58 ? 2 : place < 72 ? 3 : 4;
};

export const markTone = (mark: number): Tone => (mark >= 62 ? "positive" : mark >= 45 ? "warning" : "critical");

/** A meeting of numbers: how sure a group of votes is. */
export const leaning = (count: TallyInfo): number => {
  const all = Math.max(1, count.yes + count.open + count.no);
  return ((count.yes + count.open / 2) * 100) / all;
};

/** Levers where more is worse. */
const harmful = new Set(["violence", "inequality", "works", "prices", "severity"]);
export function effectTone({ lever, amount }: EffectInfo): Tone {
  if (/Tax$|contributions|spending/.test(lever)) return "body";
  if (budget.has(lever)) return "body";
  return amount > 0 === harmful.has(lever) ? "critical" : "positive";
}
const budget = new Set([
  "health",
  "education",
  "assistance",
  "infrastructure",
  "defence",
  "safety",
  "administration",
  "science",
]);
export const leverName = (lever: string): string => i18n.m.levers[lever] ?? lever;
/** Areas and taxes are parts of the production; the rest says how much it moves. */
export const effectText = ({ lever, amount }: EffectInfo): string => {
  const f = format();
  return budget.has(lever) ? `${f.signed(amount, 2)}% ${i18n.m.power.ofProduct}` : `${f.signed(amount)}%`;
};
