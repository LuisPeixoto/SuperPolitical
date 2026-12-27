import type { BondInfo, Said } from "../../engine/story.ts";
import { fill, i18n } from "../../i18n/index.svelte.ts";
import type { Mood } from "../../ui/face.ts";
import type { Tone } from "../../ui/types.ts";

/** How each step of affection looks on a face, in a colour and in words. */
export const warmthMoods: readonly Mood[] = ["angry", "cold", "calm", "smile", "smile"];
export const warmthTones: readonly Tone[] = ["critical", "warning", "muted", "positive", "positive"];

type Who = Pick<BondInfo, "key" | "title" | "person">;
const say = (said: Said) => (i18n.language === "en" ? said.en : said.pt);

/** What somebody is for the player. */
export function roleOf({ key, title, person }: Who): string {
  const keys: Record<string, string[] | undefined> = i18n.m.circle.keys;
  return title ? say(title) : (keys[key]?.[person.female ? 0 : 1] ?? i18n.m.circle.someone);
}

/** What can be told about how somebody feels: words, and a guess in numbers for who knows them well. */
export function feeling(bond: BondInfo): string {
  const m = i18n.m.circle;
  if (!bond.band) return m.warmth[bond.warmth]!;
  const [least, most] = bond.band;
  return least === most ? fill(m.exact, { value: least }) : fill(m.band, { least, most });
}

/** A favour in words: nobody counts them. */
export const debt = (owed: number): string =>
  i18n.m.circle.promises.debts[Math.min(3, Math.floor(Math.abs(owed) / 26))]!;
