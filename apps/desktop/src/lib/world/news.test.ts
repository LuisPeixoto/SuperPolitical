import { beforeEach, describe, expect, it } from "vitest";
import type { EventInfo, PersonCard } from "../engine/types.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { headlines, story, subjectOf } from "./news.ts";

const person = (name: string, alive = true): PersonCard => ({
  id: 1,
  name,
  female: true,
  age: 60,
  alive,
  looks: [],
  you: false,
});
const event = (changes: Partial<EventInfo>): EventInfo => ({
  id: 2,
  day: 0,
  kind: 1,
  place: { kind: "country", id: 1, name: "Brazil", namePt: "Brasil" },
  person: null,
  left: null,
  tier: null,
  offices: null,
  age: null,
  causes: [],
  change: -3.2,
  rate: 10.75,
  share: 31.4,
  taxes: 0.3,
  money: 4e9,
  people: 12_000,
  topic: 2,
  sector: 4,
  notch: 11,
  law: 40,
  party: 3,
  body: 4,
  work: 1,
  crisis: 1,
  choice: 0,
  yes: 300,
  no: 180,
  worked: true,
  cause: 1,
  seat: 0,
  second: 21.5,
  other: null,
  country: { kind: "country", id: 2, name: "Peru", namePt: "Peru" },
  region: { kind: "region", id: 3, name: "Acre", country: 1 },
  treaty: 1,
  conflict: 1,
  bloc: 1,
  motion: 1,
  dispute: 1,
  dead: 1200,
  refugees: 45_000,
  source: 0,
  profession: 2,
  faith: null,
  level: 1,
  score: 71,
  tool: 3,
  practice: 1,
  evidence: 1,
  watcher: 2,
  years: 4,
  outlet: 1,
  rumour: 1,
  goal: 1,
  group: 1,
  agency: 1,
  technology: 1,
  danger: 1,
  illness: 1,
  asset: 1,
  companies: [
    { family: "Assis", style: 0, sector: 4, place: { name: "Recife" } },
    { family: "Fava", style: 5, sector: 4, place: { name: "Sinop" } },
  ] as EventInfo["companies"],
  ...changes,
});

describe("stories", () => {
  beforeEach(() => (i18n.language = "pt-BR"));
  it("never leave a place to fill, in any language, kind or way of saying it", () => {
    for (const language of ["pt-BR", "en"] as const) {
      i18n.language = language;
      for (const id of [2, 3])
        for (let kind = 1; kind <= 149; kind += 1)
          for (const tier of [0, 1, 2, 3])
            for (const left of [null, person("Rui Lima"), person("Rui Lima", false)]) {
              const { title, text } = story(
                event({ id, kind, tier, left, person: person("Ana Farias"), age: 70, offices: 5571 }),
              );
              expect(title + text, `${language} ${kind} ${tier}`).not.toMatch(/[{}]|undefined/);
              expect(title.length).toBeGreaterThan(5);
            }
    }
  });
  it("tell a new government from another term and from a succession", () => {
    const took = (left: PersonCard | null) => story(event({ kind: 3, person: person("Ana Farias"), left })).title;
    expect(took(null)).toBe("Brasil: Ana Farias começa outro mandato");
    expect(took(person("Rui Lima"))).toBe("Brasil: Ana Farias toma posse");
    expect(took(person("Rui Lima", false))).toBe("Brasil: Ana Farias assume o governo");
  });
  it("keep what happens everywhere on the same day out of the headlines", () => {
    const isTold = (kind: number) => headlines.some((subject) => subject === subjectOf(kind));
    expect([5, 12, 15].some(isTold)).toBe(false);
    expect([2, 7, 16, 21, 24, 29].every(isTold)).toBe(true);
  });
});
