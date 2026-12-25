// The sample data of the reference screens. It exists only to compare our parts with the design: the game never shows it as real.
import type { Area, HeaderFigure, Section } from "../shell/types.ts";
import type { Tone } from "../ui/types.ts";

/** A line that wanders with a fixed seed, so every picture of it is the same. */
export function wander(seed: number, count: number, from: number, to: number, jump: number): number[] {
  let state = seed * 7919 + 17;
  const random = () => ((state = (state * 48271) % 2147483647) / 2147483647) * 2 - 1;
  let drift = 0;
  const steps = Array.from({ length: count }, () => (drift += random() * jump));
  return steps.map((step, i) => from + ((to - from) * i) / (count - 1) + step - (steps.at(-1)! * i) / (count - 1));
}

const figure = (
  label: string,
  value: string,
  change: string,
  tone: Tone,
  seed: number,
  essential = false,
): HeaderFigure => ({
  label,
  value,
  change,
  tone,
  essential,
  trend: wander(seed, 14, 5, change.startsWith("+") ? 7 : change.startsWith("−") ? 3 : 5, 0.8),
});

export const player = { person: "marina", name: "Marina Couto", role: "Presidente do Brasil" };
export const figures: HeaderFigure[] = [
  figure("PIB", "R$ 12,4 tri", "+2,1%", "positive", 1, true),
  figure("Inflação", "4,2%", "+0,3", "warning", 2, true),
  figure("Desemprego", "6,1%", "−0,4", "positive", 3, true),
  figure("Juros", "10,75%", "0,0", "muted", 4),
  figure("Dólar", "R$ 5,18", "−0,9%", "positive", 5),
  figure("Dívida/PIB", "77%", "+1,2", "warning", 6),
  figure("Popularidade", "58%", "+3", "positive", 7, true),
];
export const date = { day: "15 março 2026", time: "Domingo, 10:30" };

export const screens = {
  world: "Mundo",
  laws: "Leis",
  "floor-vote": "Votação",
  companies: "Empresas",
  profile: "Perfil",
  settings: "Ajustes",
} as const;
export type ScreenName = keyof typeof screens;
export const route = (name: ScreenName) => `/gallery/screens/${name}`;

const home = `#/gallery/screens`;
export const areas: Area[] = [
  ["world", "Mundo", `#${route("world")}`],
  ["government", "Governo", `#${route("laws")}`],
  ["politics", "Política", home],
  ["economy", "Economia", home],
  ["society", "Sociedade", home],
  ["diplomacy", "Diplomacia", home],
  ["defense", "Defesa", home],
  ["business", "Empresas", `#${route("companies")}`],
  ["news", "Notícias", home],
  ["character", "Personagem", `#${route("profile")}`],
  ["statistics", "Estatísticas", home],
  ["settings", "Config.", `#${route("settings")}`],
].map(([id, label, href]) => ({ id: id!, label: label!, icon: id!, href: href! }));

const list = (...names: (string | [string, ScreenName])[]): Section[] =>
  names.map((name) =>
    typeof name === "string"
      ? { label: name, href: `${home}#${name}` }
      : { label: name[0], href: `#${route(name[1])}` },
  );

export const frames: Record<ScreenName, { area: string; sections: Section[] }> = {
  world: { area: "world", sections: list(["Planeta", "world"], "Brasil", "Cidade de perto", "História do mundo") },
  laws: {
    area: "government",
    sections: list(
      "Gabinete",
      "Ministérios",
      ["Leis", "laws"],
      ["Votação", "floor-vote"],
      "Orçamento",
      "Obras",
      "Justiça e investigações",
      "Sala de crise",
      "Estado",
      "Prefeitura",
      "Câmara Municipal",
    ),
  },
  get "floor-vote"() {
    return this.laws;
  },
  companies: {
    area: "business",
    sections: list(["Setores e empresas", "companies"], "Minha empresa", "Bolsa e investimentos"),
  },
  profile: {
    area: "character",
    sections: list(["Perfil", "profile"], "Trabalho e carreira", "Movimentos", "Assessores"),
  },
  settings: { area: "settings", sections: list(["Ajustes", "settings"], "Partidas salvas") },
};
