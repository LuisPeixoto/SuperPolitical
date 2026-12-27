import type { Language } from "./index.svelte.ts";

/** The rules of a language are slow to load and never change, and a screen writes hundreds of numbers. So each kind of rule is loaded once. */
function kept<Options, Rule>(load: (language: Language, options: Options) => Rule) {
  const all = new Map<string, Rule>();
  return (language: Language, options: Options): Rule => {
    const name = language + JSON.stringify(options);
    let rule = all.get(name);
    if (!rule) all.set(name, (rule = load(language, options)));
    return rule;
  };
}
const numbers = kept((language, options: Intl.NumberFormatOptions) => new Intl.NumberFormat(language, options));
const dates = kept((language, options: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat(language, options));
const plurals = kept((language, options: Intl.PluralRulesOptions) => new Intl.PluralRules(language, options));

/** Numbers, money and dates as each language writes them. The minus is a real minus, as wide as the plus. */
export class Format {
  constructor(private readonly language: Language) {}

  number(value: number, digits = 0): string {
    return this.minus(
      numbers(this.language, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value),
    );
  }

  /** 12.400.000 becomes "12,4 mi". Below a thousand nothing changes. */
  compact(value: number, digits = 1): string {
    const text = numbers(this.language, { notation: "compact", maximumFractionDigits: digits }).format(value);
    return this.minus(text);
  }

  percent(value: number, digits = 0): string {
    return `${this.number(value, digits)}%`;
  }

  /** A change always shows its direction: "+2,1", "−0,4", "0,0". */
  signed(value: number, digits = 1): string {
    const text = this.number(value, digits);
    return Number(value.toFixed(digits)) > 0 ? `+${text}` : text.replace(/^−(?=[0.,]*$)/, "");
  }

  /** In any currency, with the symbol the language uses for it: "R$ 2.100", "US$ 12,4 bi", "€ 3,1 tri". */
  money(value: number, currency: string, digits = 0): string {
    const parts = numbers(this.language, { style: "currency", currency }).formatToParts(0);
    const found = parts.find((part) => part.type === "currency")?.value ?? currency;
    // English writes the dollar alone. A game with every currency has to say which one it is.
    const symbol = found === "$" ? "US$" : found;
    const amount = Math.abs(value) >= 1e6 ? this.compact(Math.abs(value)) : this.number(Math.abs(value), digits);
    return `${value < 0 ? "−" : ""}${symbol}\u00a0${amount}`;
  }

  /** The date of the simulation: "15 março 2026". It never depends on the time zone of the computer. */
  date(date: Date): string {
    const parts = dates(this.language, {
      day: "numeric",
      month: "long",
      year: "numeric",
      timeZone: "UTC",
    }).formatToParts(date);
    const part = (type: string) => parts.find((p) => p.type === type)?.value ?? "";
    return `${part("day")} ${part("month")} ${part("year")}`;
  }

  weekday(date: Date): string {
    const text = dates(this.language, { weekday: "long", timeZone: "UTC" }).format(date).replace("-feira", "");
    return text.charAt(0).toLocaleUpperCase(this.language) + text.slice(1);
  }

  plural(forms: { one: string; other: string }, count: number): string {
    const form = plurals(this.language, {}).select(count) === "one" ? forms.one : forms.other;
    return form.replace("{count}", this.number(count));
  }

  /** "jan 2026", for charts and small places. */
  monthShort(date: Date): string {
    return dates(this.language, { month: "short", year: "numeric", timeZone: "UTC" })
      .format(date)
      .replace(".", "")
      .replace(" de ", " ");
  }

  /** "outubro de 2028". */
  month(date: Date): string {
    return dates(this.language, { month: "long", year: "numeric", timeZone: "UTC" }).format(date);
  }

  private minus(text: string): string {
    return text.replace("-", "−");
  }
}
