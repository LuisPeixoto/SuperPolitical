import { en } from "./messages.en.ts";
import { ptBR } from "./messages.pt-BR.ts";

type Widen<T> = T extends string ? string : { [K in keyof T]: Widen<T[K]> };
export type Messages = Widen<typeof ptBR>;
export type Language = "pt-BR" | "en";

const catalogues: Record<Language, Messages> = { "pt-BR": ptBR, en };
export const languages = Object.keys(catalogues) as Language[];

/** The language in use. Components read `i18n.m` and change with it. */
class I18n {
  language = $state<Language>("pt-BR");
  /** Makes every sentence 40% longer, to find layouts that only fit one language. */
  stretched = $state(false);
  m = $derived<Messages>(this.stretched ? stretch(catalogues[this.language]) : catalogues[this.language]);
}

export const i18n = new I18n();

function stretch<T>(node: T): T {
  if (typeof node === "string") {
    const extra = Math.ceil(node.length * 0.4);
    return `${node}${" ampliado".repeat(Math.ceil(extra / 9)).slice(0, extra)}` as T;
  }
  if (Array.isArray(node)) return node.map(stretch) as T;
  return Object.fromEntries(Object.entries(node as object).map(([key, value]) => [key, stretch(value)])) as T;
}

/** Puts values in the places marked `{name}`. A place without a value is a mistake in the code, so it stays visible. */
export function fill(text: string, values: Record<string, string | number>): string {
  return text.replace(/\{(\w+)\}/g, (place, name: string) => (name in values ? String(values[name]) : place));
}
