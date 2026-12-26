import type { PostInfo, Relative } from "../engine/lives.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { game } from "../stores/game.svelte.ts";
import { life } from "../stores/life.svelte.ts";
import type { Tone } from "../ui/types.ts";
import { blocName } from "./affairs.ts";
import { companyName } from "./economy.ts";

/** "Médica-chefe", by the trade, how high it is and who has it. */
export function titleOf(profession: number, level: number, female: boolean): string {
  const title = life.rules?.professions[profession]?.levels[level];
  if (!title) return "";
  return i18n.language === "pt-BR" ? (female ? title.f : title.m) : title.en;
}

/** Who pays: a company with a name, the city, a school or an organization. */
export function employerOf(post: PostInfo): string {
  const m = i18n.m.lives.work;
  if (post.company) return companyName(post.company);
  if (post.bloc !== null) return blocName(post.bloc);
  return fill(m.employers[post.employer] ?? "", { place: post.place ? game.name(post.place) : "" });
}

/** What a relative does: an office, a party, a trade or an age. */
export function doing(one: Relative): string {
  const m = i18n.m.lives.family;
  if (!one.person.alive) return m.dead;
  if (one.office) return fill(i18n.m.person.office, { place: game.name(one.office) });
  if (one.leads) return m.leads;
  if (one.profession === null) return m.grows;
  return i18n.m.traits.professions[one.profession]?.[one.person.female ? 0 : 1] ?? "";
}

export const kinOf = (one: Relative): string => i18n.m.lives.family.kinds[one.kind]?.[one.person.female ? 0 : 1] ?? "";

/** From hate to affection. */
export const feelingTone = (feeling: number): Tone =>
  feeling > 18 ? "positive" : feeling < -14 ? "critical" : "warning";
export const sureTones: readonly Tone[] = ["critical", "warning", "positive"];
