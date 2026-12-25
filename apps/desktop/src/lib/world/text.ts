import type { Day, FigureName, PersonCard, PlaceId, PlaceKind, SummaryName, TraitsInfo } from "../engine/types.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { asDate, format, game } from "../stores/game.svelte.ts";
import { faceKey } from "../ui/face.ts";

/** How long ago something happened, in the time of the simulation. */
export function ago(day: Day, now = game.day ?? day): string {
  const [m, f, days] = [i18n.m.time, format(), now - day];
  if (days <= 0) return m.today;
  if (days === 1) return m.yesterday;
  if (days < 60) return f.plural(m.daysAgo, days);
  if (days < 730) return f.plural(m.monthsAgo, Math.round(days / 30.4));
  return f.plural(m.yearsAgo, Math.round(days / 365.25));
}

export const date = (day: Day): string => format().date(asDate(day));

/** 203.080.756 as "203,1 mi" in small places. Below ten thousand the number is whole. */
export function people(count: number): string {
  return count < 10_000 ? format().number(count) : format().compact(count);
}

const money = new Set<FigureName>(["gdp", "income", "revenue", "spending", "debt", "gdpPerPerson", "incomePerPerson"]);

/** A figure of a place as people read it. */
export function figure(name: FigureName, value: number | null): string {
  const f = format();
  if (value === null) return i18n.m.world.noData;
  if (money.has(name)) return f.money(value, "USD");
  switch (name) {
    case "area":
      // The engine counts in hectares, which are whole even for the smallest places.
      return `${value < 10_000 ? f.number(value / 100, 1) : people(value / 100)} km²`;
    case "unemployment":
      return f.percent(value, 1);
    case "debtOfRevenue":
      return f.percent(value);
    case "development":
      return f.number(value / 1000, 2);
    case "density":
      return f.number(value, value < 100 ? 1 : 0);
    case "bedsPerTenThousand":
    case "homicidesPerHundredThousand":
      return f.number(value, 1);
    default:
      return people(value);
  }
}

export function summary(name: SummaryName, value: number): string {
  return name === "children" || name === "old" ? format().percent(value, 1) : format().compact(value);
}

export const portrait = (person: PersonCard): string => faceKey({ ...person, seed: person.id });

export const profession = (person: { female: boolean }, traits: TraitsInfo): string =>
  i18n.m.traits.professions[traits.profession]?.[person.female ? 0 : 1] ?? "";

/** Where a belief stands: at one end, in the middle or at the other. */
export const belief = (at: number, value: number): string =>
  i18n.m.traits.beliefEnds[at]![value < 40 ? 0 : value > 60 ? 2 : 1]!;

export const address = ({ kind, id }: PlaceId): string => `#/${addresses[kind]}/${id}`;
const addresses: Record<PlaceKind, string> = { country: "country", region: "region", town: "city" };

/** "estado" of a region, "município" of a town, in the words of the country. */
export function kindOf(place: PlaceId, country: number): string {
  const info = game.info?.countries[country];
  if (!info || place.kind === "country") return "";
  const word = place.kind === "region" ? info.regionWord : info.townWord;
  return word.charAt(0).toLocaleUpperCase(i18n.language) + word.slice(1);
}

export const inside = (word: string, place: string): string => fill(i18n.m.place.inside, { word, place });
