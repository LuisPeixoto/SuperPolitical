import { beforeEach, describe, expect, it } from "vitest";
import type { EventInfo, PersonCard } from "../engine/types.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { story } from "./news.ts";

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
  ...changes,
});

describe("stories", () => {
  beforeEach(() => (i18n.language = "pt-BR"));
  it("never leave a place to fill, in any language, kind or way of saying it", () => {
    for (const language of ["pt-BR", "en"] as const) {
      i18n.language = language;
      for (const id of [2, 3])
        for (const kind of [1, 2, 3, 4, 5, 6] as const)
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
});
