import type { PersonDetails } from "../engine/types.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { asDate, game } from "../stores/game.svelte.ts";
import type { Tone } from "../ui/types.ts";
import { profession } from "./text.ts";

export interface Moment {
  when: string;
  title: string;
  tone: Tone;
}

const year = (day: number) => String(asDate(day).getUTCFullYear());

/** The life of somebody: what comes from who they are, and then what the record says. */
export function biography(person: PersonDetails): Moment[] {
  const m = i18n.m.person;
  const degree = i18n.m.traits.degrees[person.traits.degree] ?? "";
  const born = person.home
    ? fill(m.bornAt, { place: person.home.name })
    : fill(m.born, { country: game.name(person.country) });
  const moments: Moment[] = [{ when: year(person.birth), title: born, tone: "muted" }];
  const now = person.death ?? game.day ?? person.birth;
  if (person.studied < now) {
    moments.push({ when: year(person.studied), title: fill(m.studied, { degree }), tone: "party-1" });
    const began = fill(m.began, { profession: profession(person, person.traits) });
    moments.push({ when: year(person.studied + 366), title: began, tone: "party-1" });
  }
  const took = person.life.filter((event) => event.kind === 3 && event.place);
  // Who already governed on the first day has no event for it, only the date.
  if (person.office && !took.some((event) => event.day >= person.office!.since))
    moments.push({
      when: year(person.office.since),
      title: fill(m.took, { place: game.name(person.office.place) }),
      tone: "positive",
    });
  for (const event of [...took].reverse()) {
    const text = event.left ? m.took : m.again;
    moments.push({ when: year(event.day), title: fill(text, { place: game.name(event.place!) }), tone: "positive" });
  }
  if (person.death !== null)
    moments.push({ when: year(person.death), title: fill(m.died, { age: person.age }), tone: "critical" });
  // The first moments and the last ones: a long career would not fit.
  return moments.length > 8 ? [...moments.slice(0, 3), ...moments.slice(-5)] : moments;
}
