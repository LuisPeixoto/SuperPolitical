import type { FactInfo, MarketDetails } from "../engine/horizon.ts";
import type { CompanyInfo } from "../engine/types.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { format } from "../stores/game.svelte.ts";
import { horizon } from "../stores/horizon.svelte.ts";
import type { Tone } from "../ui/types.ts";
import { companyName } from "./economy.ts";
import { people } from "./text.ts";

/** A text of the rules in the language of the player. */
export const told = (one: { pt: string; en: string } | undefined): string =>
  one ? (i18n.language === "pt-BR" ? one.pt : one.en) : "";
export const noted = (one: { notePt: string; noteEn: string } | undefined): string =>
  one ? (i18n.language === "pt-BR" ? one.notePt : one.noteEn) : "";

export const technology = (at: number | null) => horizon.rules?.progress.technologies[at ?? -1];
export const danger = (at: number | null) => horizon.rules?.progress.dangers[at ?? -1];
export const illness = (at: number | null) => horizon.rules?.progress.illnesses[at ?? -1];

/** Kinds of what is bought and sold, as the engine numbers them. */
export const kinds = { share: 0, linked: 1, fixed: 2, fund: 3, property: 4, good: 5, coin: 6, money: 7 } as const;

/** The name of something that is bought and sold. */
export function assetName(kind: number, which: number, of?: CompanyInfo | string | null): string {
  const { market } = i18n.m.horizon;
  const rules = horizon.rules?.markets;
  if (kind === kinds.share) return of && typeof of === "object" ? companyName(of) : market.kinds[0]!;
  if (kind === kinds.fund) return told(rules?.funds[which]);
  if (kind === kinds.good) return told(rules?.goods[which]);
  if (kind === kinds.coin) return told(rules?.coins[which]);
  if (kind === kinds.money) return typeof of === "string" ? of : market.kinds[7]!;
  return market.kinds[kind] ?? "";
}

/** The kinds of what somebody owns, each one with its part. */
export function shares(positions: NonNullable<MarketDetails["wealth"]>["positions"]) {
  const tones: Tone[] = ["you", "positive", "party-3", "party-2", "party-1", "warning", "critical", "undecided"];
  const all = positions.reduce((sum, one) => sum + one.value, 0) || 1;
  const sums = new Map<number, number>();
  for (const one of positions) sums.set(one.kind, (sums.get(one.kind) ?? 0) + one.value);
  return [...sums]
    .sort((a, b) => b[1] - a[1])
    .map(([kind, value]) => ({
      kind,
      value,
      share: (value * 100) / all,
      tone: tones[kind]!,
      label: i18n.m.horizon.market.kinds[kind]!,
    }));
}

/** A number of an adviser, written as the rest of the game writes it. */
export function factText({ value, unit }: FactInfo, coin: string): string {
  const [f, m] = [format(), i18n.m.horizon.advisers];
  switch (unit) {
    case "percent":
      return f.percent(value, 1);
    case "money":
      return f.money(value, coin);
    case "usd":
      return f.money(value, "USD");
    case "people":
      return people(value);
    case "area":
      return fill(m.units.area, { value: f.number(value) });
    case "tonnes":
      return fill(m.units.tonnes, { value: f.compact(value) });
    case "degrees":
      return fill(m.units.degrees, { value: f.number(value, 2) });
    default:
      return f.number(value);
  }
}

/** The answer of an adviser in the words of the game, with its own numbers in it. */
export function answerText(answer: string, facts: readonly FactInfo[], coin: string): string {
  const { answers } = i18n.m.horizon.advisers;
  const values = Object.fromEntries(facts.map((one) => [one.key, factText(one, coin)]));
  const now = facts[0]?.value ?? 0;
  const before = facts.find((one) => one.key.endsWith("Before"))?.value;
  const way = before === undefined ? 0 : now > before + 0.05 ? 1 : now < before - 0.05 ? 2 : 0;
  const texts = answers[answer as keyof typeof answers];
  if (!texts) return "";
  return fill(typeof texts === "string" ? texts : (texts[way] ?? texts[0] ?? ""), values);
}
