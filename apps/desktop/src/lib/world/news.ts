import type { EventInfo } from "../engine/types.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { format, game } from "../stores/game.svelte.ts";
import type { Tone } from "../ui/types.ts";

/** A story written from an event, with ready templates (IA-03). It says nothing that is not in the event. */
export interface Story {
  title: string;
  text: string;
  icon: string;
  tone: Tone;
}

export function story(event: EventInfo, cause?: EventInfo): Story {
  const m = i18n.m.news;
  const [title, text, icon, tone] = pieces(event, cause);
  const values = {
    place: event.place ? game.name(event.place) : i18n.m.world.title,
    person: event.person?.name ?? "",
    left: event.left?.name ?? "",
    age: event.age ?? "",
    offices: format().number(event.offices ?? 0),
  };
  return { title: fill(title ?? m.began[0]!, values), text: fill(text ?? "", values), icon, tone };
}

function pieces(event: EventInfo, cause?: EventInfo): [string | undefined, string | undefined, string, Tone] {
  const m = i18n.m.news;
  // Two ways to say the same, so a year of news does not read like a list. The number of the event chooses.
  const other = event.id % 2 === 1;
  switch (event.kind) {
    case 2: {
      const [title, text] = (other ? m.election2 : m.election)[event.tier ?? 0] ?? [];
      return [title, text, event.tier === 1 ? "laws" : "elections", "party-1"];
    }
    case 3: {
      if (!event.left) return [...pair(m.again), "government", "positive"];
      if (cause?.kind === 4 || !event.left.alive) return [...pair(m.successor), "government", "warning"];
      return [...pair(other ? m.office2 : m.office), "government", "positive"];
    }
    case 4:
      return [...pair(event.place?.kind === "country" ? m.died : m.diedOut), "character", "critical"];
    case 5:
      return [...pair(m.fiscal), "economy", "muted"];
    case 6:
      return [...pair(m.parliament), "laws", "party-2"];
    default:
      return [...pair(m.began), "world", "ink"];
  }
}

const pair = (texts: readonly string[]): [string | undefined, string | undefined] => [texts[0], texts[1]];

/** Where to put the event on the map: the point of the name of its place. */
export function point(event: EventInfo): [number, number] | undefined {
  const info = game.info;
  if (!info || !event.place) return undefined;
  const { kind, id, region } = event.place;
  const at =
    kind === "country" ? info.countries[id]?.label : info.regions[kind === "region" ? id : (region ?? 0)]?.slice(2, 4);
  return at ? [Number(at[0]) / 1e5, Number(at[1]) / 1e5] : undefined;
}
