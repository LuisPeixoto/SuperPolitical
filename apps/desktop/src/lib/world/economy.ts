import type { CompanyInfo, EconomyIndicator, IndicatorName, SocialIndicator, Told } from "../engine/types.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { format } from "../stores/game.svelte.ts";
import type { Tone } from "../ui/types.ts";

/** "Klein Mineração", "Grupo Assis" or "Energia do Estado": the engine sends the family and the style, and each language has its words. */
export function companyName(company: CompanyInfo): string {
  const { companies, companyWords } = i18n.m.lists;
  return fill(companies[company.style] ?? companies[0]!, {
    family: company.family,
    word: companyWords[company.sector] ?? "",
    town: company.place.name,
  });
}

export const riskTone = (risk: number): Tone => (risk < 3 ? "positive" : risk < 10 ? "warning" : "critical");
export const riskWord = (risk: number): string => i18n.m.companies.risks[risk < 3 ? 0 : risk < 10 ? 1 : 2]!;

/** How each number is written: as money, in percent, in years, and so on. */
type Shape = "money" | "percent" | "points" | "plain" | "count" | "years" | "perThousand" | "index" | "dollar";
const shapes: Record<EconomyIndicator | SocialIndicator | IndicatorName, Shape> = {
  nominal: "money",
  product: "money",
  each: "money",
  growth: "percent",
  inflation: "percent",
  idle: "percent",
  income: "money",
  leastWage: "money",
  power: "money",
  productivity: "money",
  balance: "money",
  exports: "money",
  imports: "money",
  dollar: "dollar",
  debt: "percent",
  deficit: "percent",
  foreign: "money",
  consumption: "money",
  savings: "percent",
  inequality: "points",
  confidence: "plain",
  policy: "percent",
  approval: "percent",
  people: "count",
  births: "perThousand",
  deaths: "perThousand",
  life: "years",
  migration: "perThousand",
  poverty: "percent",
  literacy: "percent",
  schooling: "percent",
  hunger: "percent",
  sanitation: "percent",
  health: "percent",
  development: "index",
  mobility: "plain",
  babies: "perThousand",
  homicides: "plain",
  defence: "percent",
  readiness: "percent",
  strength: "plain",
  worldTrust: "plain",
  tension: "plain",
  clean: "percent",
  carbon: "plain",
  margin: "percent",
  companies: "count",
  profits: "percent",
  roads: "plain",
  water: "plain",
  grid: "plain",
  internet: "plain",
};
/** In the screen of the economy the balance is money. Up close it is a part of the production. */
const upClose: Partial<Record<IndicatorName, Shape>> = { balance: "percent" };

export type AnyIndicator = keyof typeof shapes;

function write(shape: Shape, value: number, currency: string): string {
  const f = format();
  switch (shape) {
    case "money":
      return f.money(value, currency);
    case "dollar":
      return f.money(value, currency, value < 100 ? 2 : 0);
    case "percent":
      return f.percent(value, Math.abs(value) >= 1000 ? 0 : 1);
    case "points":
      return f.number(value / 100, 2);
    case "index":
      return f.number(value / 1000, 2);
    case "count":
      return f.compact(value);
    case "years":
      return fill(i18n.m.units.years, { value: f.number(value, 1) });
    case "perThousand":
      return fill(i18n.m.units.perThousand, { value: f.number(value, 1) });
    case "plain":
      return f.number(value, 1);
  }
}

export const valueOf = (name: AnyIndicator, value: number, currency: string): string =>
  write(shapes[name], value, currency);
export const upCloseValue = (name: IndicatorName, value: number, currency: string): string =>
  write(upClose[name] ?? shapes[name], value, currency);

/** The change in a year: in percent for amounts and in points for what is already a share. */
export function changeOf(name: AnyIndicator, told: Told): string | undefined {
  if (told.change === null) return undefined;
  const f = format();
  switch (shapes[name]) {
    case "money":
      return name === "balance" || name === "foreign" ? undefined : `${f.signed(told.change)}%`;
    case "dollar":
    case "count":
      return `${f.signed(told.change)}%`;
    case "points":
      return f.signed(told.change / 100, 2);
    case "index":
      return f.signed(told.change / 1000, 2);
    default:
      return f.signed(told.change);
  }
}

/** More of these is worse. */
const harmful = new Set<AnyIndicator>([
  "inflation",
  "idle",
  "debt",
  "deficit",
  "inequality",
  "tension",
  "carbon",
  "deaths",
  "poverty",
  "hunger",
  "babies",
  "dollar",
  "homicides",
  "imports",
]);
export function changeTone(name: AnyIndicator, change: number | null): Tone {
  if (change === null || Math.abs(change) < 0.05) return "muted";
  return change > 0 === harmful.has(name) ? "critical" : "positive";
}

/** Marks for an axis: round numbers that hold every value. */
export function axis(values: readonly number[], count = 4): { min: number; max: number; ticks: number[] } {
  const [low, high] = [Math.min(...values), Math.max(...values)];
  const span = Math.max(high - low, Math.abs(high) * 0.05, 0.4);
  const rough = span / (count - 1);
  const power = 10 ** Math.floor(Math.log10(rough));
  const size = [1, 2, 2.5, 5, 10].map((n) => n * power).find((n) => n >= rough) ?? rough;
  const min = Math.floor(low / size) * size;
  const ticks = [min];
  while (ticks.at(-1)! < high - size * 1e-6 || ticks.length < 3) ticks.push(ticks.at(-1)! + size);
  return { min, max: ticks.at(-1)!, ticks };
}

/** The digits that tell the marks of an axis apart. */
export const digits = (ticks: readonly number[]): number => {
  const step = Math.abs((ticks[1] ?? 1) - (ticks[0] ?? 0));
  return step >= 1 ? 0 : step >= 0.1 ? 1 : 2;
};
