import type { CaseInfo, ChatInfo, OutletInfo, TrendInfo } from "../engine/institutions.ts";
import type { EventInfo } from "../engine/types.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { game } from "../stores/game.svelte.ts";
import { institutions } from "../stores/institutions.svelte.ts";
import { bodyName, lawName } from "../stores/power.svelte.ts";
import type { Tone } from "../ui/types.ts";
import { story } from "./news.ts";

/** A text of the rules in the language of the player. */
export const told = (one: { pt: string; en: string } | undefined): string =>
  one ? (i18n.language === "pt-BR" ? one.pt : one.en) : "";

export const practiceName = (at: number | null): string => told(institutions.rules?.practices[at ?? -1]);
export const outletName = (at: number | null): string => told(institutions.rules?.outlets[at ?? -1]);
export const outletKind = (at: number): string =>
  told(institutions.rules?.outletKinds.find((kind) => kind.id === institutions.rules?.outlets[at]?.kind));
export const watcherName = (at: number | null): string => told(institutions.rules?.watchers[at ?? -1]);
export const groupName = (at: number | null): string => told(institutions.rules?.groups[at ?? -1]);
export const goalName = (at: number | null): string => told(institutions.rules?.goals[at ?? -1]);
export const agencyName = (number: number | null): string =>
  told(institutions.rules?.agencies.find((one) => one.number === number));
export const guardName = (at: number | null): string => told(institutions.rules?.guards[at ?? -1]);

/** Four ways to look at a government: with it, in the middle, with questions and against it. */
export const sideOf = (stance: number): 0 | 1 | 2 | 3 => (stance > 14 ? 0 : stance > -8 ? 1 : stance > -32 ? 2 : 3);
export const sideTones: readonly Tone[] = ["positive", "party-1", "warning", "critical"];
export const dangerTones: readonly Tone[] = ["positive", "warning", "critical"];

/** Good news (0), bad news (1) or neither (2), by the colour it has everywhere. */
function kindOfNews(tone: Tone): 0 | 1 | 2 {
  return tone === "positive" ? 0 : tone === "critical" || tone === "warning" ? 1 : 2;
}

/** The same fact as each outlet tells it: a headline, a line and what it chooses to show. */
export function framed(event: EventInfo, outlet: OutletInfo): { title: string; text: string; points: string[] } {
  const { title, text, tone } = story(event);
  const frame = i18n.m.institutions.frames[kindOfNews(tone)]?.[sideOf(outlet.stance)] ?? [];
  return { title: fill(frame[0] ?? "{title}", { title }), text, points: frame.slice(1) };
}

/** What a stranger writes, from what happened, from how they feel and from who they are. */
export function wordsOf(chat: ChatInfo): string {
  const { chats, crowds } = i18n.m.institutions.network;
  const { title } = story(chat.event);
  const mood = chat.mood > 24 ? 0 : chat.mood > -24 ? 1 : 2;
  const text = chat.words === 2 ? crowds[chat.crowd]?.[mood] : chats[mood]?.[chat.words];
  return fill(text ?? "{title}", { title });
}

const camel = (text: string): string =>
  text
    .split(/[^\p{L}\p{N}]+/u)
    .filter((word) => word.length > 2)
    .slice(0, 3)
    .map((word) => word[0]!.toLocaleUpperCase(i18n.language) + word.slice(1))
    .join("");

/** "#ReformaTributária": what people write to talk about the same thing. */
export function tagOf(event: EventInfo): string {
  const { tags } = i18n.m.institutions.network;
  if (event.law !== null) return `#${camel(lawName(event.law))}`;
  if (event.practice !== null && event.practice !== undefined) return `#${camel(practiceName(event.practice))}`;
  if (event.body !== null) return `#${camel(bodyName(event.body))}`;
  const tag = tags[event.kind];
  return tag ? `#${tag}` : `#${camel(event.place ? game.name(event.place) : story(event).title)}`;
}

/** Two events about the same thing are one subject. */
export const subjects = (trends: readonly TrendInfo[]): TrendInfo[] =>
  trends.filter((one, at) => trends.findIndex((other) => tagOf(other.event) === tagOf(one.event)) === at);

/** Who somebody accused is: a ministry, a place or a party. */
export function roleOf(one: CaseInfo): string {
  const m = i18n.m.institutions.justice;
  if (one.rank === 1 && one.body !== null) return bodyName(one.body);
  if (one.office) return fill(m.ranks[one.rank] ?? "", { place: game.name(one.office) });
  return m.ranks[one.rank === 1 ? 6 : Math.max(4, one.rank)] ?? "";
}
