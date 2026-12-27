import type { EventInfo, Subject } from "../engine/types.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { format, game } from "../stores/game.svelte.ts";
import type { Tone } from "../ui/types.ts";
import { bodyName, lawName, partyName, power, said, workName } from "../stores/power.svelte.ts";
import { race } from "../stores/race.svelte.ts";
import {
  blocName,
  conflictOf,
  disputeOf,
  goalOf,
  motionOf,
  noteOf,
  said as told,
  sourceOf,
  treatyOf,
} from "./affairs.ts";
import { companyName } from "./economy.ts";
import { titleOf } from "./lives.ts";
import { horizon } from "../stores/horizon.svelte.ts";
import { institutions } from "../stores/institutions.svelte.ts";
import { life } from "../stores/life.svelte.ts";

/** A story written from an event, with ready templates (IA-03). It says nothing that is not in the event. */
export interface Story {
  title: string;
  text: string;
  icon: string;
  tone: Tone;
}

export function story(event: EventInfo, cause?: EventInfo): Story {
  const { lists, topics } = i18n.m;
  const [title, text, icon, tone] = pieces(event, cause);
  const f = format();
  const share = (value: number | null) => (value === null ? "" : f.percent(value, Math.abs(value) < 100 ? 1 : 0));
  // A fall is told with its own word, so the number goes without the sign.
  const size = (value: number | null) => share(value === null ? null : Math.abs(value));
  const [company, other] = event.companies;
  const values = {
    place: event.place ? game.name(event.place) : i18n.m.world.title,
    person: event.person?.name ?? "",
    left: event.left?.name ?? "",
    age: event.age ?? "",
    offices: f.number(event.offices ?? 0),
    change: signless.has(event.kind) ? size(event.change) : `${f.signed(event.change ?? 0)}%`,
    share: share(event.share),
    rate: event.rate === null ? "" : f.percent(event.rate, 2),
    taxes: `${f.signed(event.taxes ?? 0)}%`,
    money: event.money === null ? "" : f.money(Math.abs(event.money), "USD"),
    people: f.compact(event.people ?? 0),
    rating: lists.ratings[event.notch ?? 0] ?? "",
    why: topics[event.topic ?? 0] ?? "",
    basket: lists.basket[event.topic ?? 0] ?? "",
    group: lists.groups[event.topic ?? 0] ?? "",
    cause: lists.causes[event.topic ?? 0] ?? "",
    sector: lists.sectors[event.sector ?? 0] ?? "",
    product: lists.products[event.sector ?? 0] ?? "",
    company: company ? companyName(company) : "",
    other: other ? companyName(other) : "",
    law: lawName(event.law),
    party: partyName(event.party),
    body: bodyName(event.body),
    work: workName(event.work),
    trouble: (i18n.m.works.troubles[event.topic ?? 0] ?? "").toLocaleLowerCase(),
    yes: f.number(event.yes ?? 0),
    no: f.number(event.no ?? 0),
    crisis: said(crisisOf(event)?.name),
    choice: chosen(event),
    seat: officeOf(event.seat, false),
    rival: event.other?.name ?? (event.country ? game.name(event.country) : ""),
    second: share(event.second),
    movement: causeOf(event)?.name ?? "",
    note: causeOf(event)?.note ?? "",
    heard: i18n.m.votes.heard[event.worked ? 0 : 1]!,
    ...abroad(event),
    ...living(event),
    ...watched(event),
    ...slow(event),
  };
  return { title: fill(title ?? i18n.m.news.began[0]!, values), text: fill(text ?? "", values), icon, tone };
}

/** The words of science, nature, markets, a company and forecasts. */
function slow(event: EventInfo): Record<string, string> {
  if (event.kind < 134) return {};
  const { words, advisers, market } = i18n.m.horizon;
  const rules = horizon.rules;
  const pt = i18n.language === "pt-BR";
  const f = format();
  const of = (one: { pt: string; en: string } | undefined) => (one ? (pt ? one.pt : one.en) : "");
  const technology = rules?.progress.technologies[event.technology ?? -1];
  const dead = event.dead ?? 0;
  return {
    technology: of(technology),
    technologyNote: (pt ? technology?.notePt : technology?.noteEn) ?? "",
    firstOne: event.worked ? words.first : words.later,
    jobs: f.compact(event.people ?? 0),
    people: f.compact(event.people ?? 0),
    staff: f.number(event.people ?? 0),
    lives: dead ? f.plural(words.lives, dead) : words.noLives,
    homeless: f.compact(event.refugees ?? 0),
    illness: of(rules?.progress.illnesses[event.illness ?? -1]),
    regions: f.number(event.offices ?? 0),
    answer: of(rules?.progress.answers[event.choice ?? -1]),
    degrees: f.number((event.score ?? 0) / 1000, 1),
    trade: event.worked ? words.bought : words.sold,
    asset: (market.kinds[event.asset ?? 0] ?? "").toLocaleLowerCase(i18n.language),
    change: f.percent(Math.abs(event.change ?? 0)),
    firm: words.firm[event.choice ?? 0] ?? "",
    result: event.worked ? words.worked : words.failed,
    mission: of(rules?.markets.missions[event.choice ?? -1]),
    topic: advisers.topics[event.choice ?? 0] ?? "",
    verdict: event.worked ? words.right : words.wrong,
    faith: of(rules?.culture.faiths[event.faith ?? -1]),
  };
}

/** The words of courts, press, groups and secrets. */
function watched(event: EventInfo): Record<string, string> {
  const { words, network } = i18n.m.institutions;
  const rules = institutions.rules;
  const pt = i18n.language === "pt-BR";
  const of = (one: { pt: string; en: string } | undefined) => (one ? (pt ? one.pt : one.en) : "");
  const guilty = event.kind === 117 && event.worked;
  const money = event.money === null ? "" : format().money(event.money, "USD");
  return {
    practice: of(rules?.practices[event.practice ?? -1]),
    evidence: of(rules?.evidence[event.evidence ?? -1]),
    watcher: of(rules?.watchers[event.watcher ?? -1]),
    outlet: of(rules?.outlets[event.outlet ?? -1]) || i18n.m.areas.news,
    verdict: guilty ? words.convicted : words.acquitted,
    sentence: guilty ? fill(words.sentence, { years: event.years ?? 0, money }) : words.free,
    removed: event.worked ? words.removed : words.stays,
    ruling: event.worked ? words.kept : words.struck,
    recount: event.worked ? words.recountYes : words.recountNo,
    secret: of(rules?.goals[event.goal ?? -1]),
    guard: of(rules?.guards[event.goal ?? -1]),
    held: event.worked ? words.held : words.broke,
    found: event.worked ? words.found : words.nothing,
    rumour: fill(of(rules?.rumours[event.rumour ?? -1]), { person: event.person?.name ?? "" }),
    believed: event.worked ? words.believed : words.doubted,
    answer: words.answers[event.choice ?? 0] ?? "",
    group: of(rules?.groups[event.group ?? -1]),
    agency: of(rules?.agencies.find((one) => one.number === event.agency)),
    why: event.worked ? words.technical : words.close,
    about: network.abouts[event.topic ?? 0] ?? "",
    heard: event.worked ? words.heard : words.twisted,
  };
}

/** The words of what happens in a life. */
function living(event: EventInfo): Record<string, string> {
  const { words, work, free } = i18n.m.lives;
  const exam = life.rules?.professions[event.profession ?? 0]?.exam;
  const pt = i18n.language === "pt-BR";
  const course = event.kind === 106 ? life.rules?.courses[event.topic ?? 0] : undefined;
  const tools = Object.values(free.names);
  // The number of each tool of the engine, and the button that has it.
  const button = [0, 3, 3, 0, 0, 0, 7, 0, 0, 1, 2, 3, 4, 5, 5, 6, 8, 9][event.tool ?? 0] ?? 0;
  return {
    title: titleOf(event.profession ?? 0, event.level ?? 0, event.person?.female ?? false),
    hired: event.worked ? words.hired : words.notHired,
    raise: event.worked ? words.raised : words.notRaised,
    exam: `${event.worked ? words.passed : words.failed}: ${exam ? (pt ? exam.pt : exam.en) : ""}`,
    course: course ? (pt ? course.pt : course.en) : "",
    how: work.hows[event.choice ?? 0] ?? "",
    score: String(event.score ?? 0),
    tool: tools[button] ?? "",
    caught: event.worked ? words.quiet : words.caught,
  };
}

/** The words of what happens between countries. */
function abroad(event: EventInfo): Record<string, string> {
  const { words, regimes, and } = i18n.m.affairs;
  const f = format();
  const [place, country] = [event.place ? game.name(event.place) : "", event.country ? game.name(event.country) : ""];
  return {
    country: country || (event.region ? "" : i18n.m.world.title),
    region: event.region?.name ?? "",
    parties: !country || country === place ? place : `${place} ${and} ${country}`,
    treaty: told(treatyOf(event.treaty)).toLocaleLowerCase(i18n.language),
    conflict: told(conflictOf(event.conflict)),
    dispute: told(disputeOf(event.dispute)).toLocaleLowerCase(i18n.language),
    disputeNote: noteOf(disputeOf(event.dispute)),
    bloc: blocName(event.bloc),
    motion: told(motionOf(event.motion)),
    dead: f.number(event.dead ?? 0),
    refugees: f.compact(event.refugees ?? 0),
    source: told(sourceOf(event.source ?? 0)).toLocaleLowerCase(i18n.language),
    goal: goalOf(event.topic ?? 0).toLocaleLowerCase(i18n.language),
    regime: (regimes[event.choice ?? 0] ?? "").toLocaleLowerCase(i18n.language),
    punish: event.choice === 1 ? words.embargo : words.sanctions,
    settled: event.worked ? words.talked : words.faded,
    ending: words.endings[event.choice ?? 0] ?? "",
    coup: event.worked ? words.coup : words.failedCoup,
    missionEnd: event.worked ? words.missionWorked : words.missionFailed,
    visit: event.worked ? words.visitGood : words.visitPoor,
    helped: country || place,
    helper: event.bloc === null ? place : blocName(event.bloc),
  };
}

/** The cause of a movement, in the language of the player. */
export function causeOf(event: Pick<EventInfo, "cause">): { name: string; note: string; icon: string } | undefined {
  const found = race.rules?.causes.find((one) => one.number === event.cause);
  if (!found) return undefined;
  const pt = i18n.language === "pt-BR";
  return { name: pt ? found.pt : found.en, note: pt ? found.notePt : found.noteEn, icon: found.icon };
}

const crisisOf = (event: EventInfo) => power.rules?.crises.find((crisis) => crisis.number === event.crisis);

/** The name of an office in dispute: what it governs, or who has it. */
export function officeOf(seat: number | null, person: boolean, female = true): string {
  const texts = i18n.m.votes.race;
  if (seat === null) return "";
  return person ? (texts.seats[seat as 0]?.[female ? 0 : 1] ?? "") : (texts.office[seat as 0] ?? "");
}

/** What was decided in a crisis and whether it worked. */
function chosen(event: EventInfo): string {
  const words = i18n.m.crisisWords;
  const option = crisisOf(event)?.options[event.choice ?? -1];
  return option ? fill(event.worked ? words.worked : words.failed, { option: said(option.name) }) : words.ignored;
}

/** Recession, more people without work, a currency that falls and changes of violence say the direction in words. */
const signless = new Set([7, 9, 13, 34, 35]);

const looks: Record<number, [string, Tone]> = {
  7: ["economy", "critical"],
  8: ["economy", "positive"],
  9: ["society", "critical"],
  10: ["economy", "warning"],
  11: ["economy", "positive"],
  12: ["trade", "party-1"],
  13: ["trade", "critical"],
  14: ["trade", "warning"],
  15: ["government", "party-1"],
  16: ["laws", "warning"],
  17: ["statistics", "party-2"],
  18: ["statistics", "critical"],
  19: ["business", "warning"],
  20: ["character", "party-1"],
  21: ["business", "positive"],
  22: ["business", "critical"],
  23: ["business", "party-2"],
  24: ["alert", "critical"],
  25: ["society", "positive"],
  26: ["alert", "warning"],
  27: ["government", "critical"],
  28: ["environment", "warning"],
  29: ["energy", "critical"],
  30: ["environment", "critical"],
  31: ["works", "positive"],
  32: ["health", "critical"],
  33: ["health", "positive"],
  34: ["safety", "critical"],
  35: ["safety", "positive"],
  36: ["world", "critical"],
  37: ["laws", "party-1"],
  38: ["laws", "positive"],
  39: ["laws", "warning"],
  40: ["laws", "critical"],
  41: ["justice", "warning"],
  42: ["character", "party-1"],
  43: ["character", "warning"],
  44: ["government", "party-2"],
  45: ["politics", "positive"],
  46: ["politics", "critical"],
  47: ["works", "party-1"],
  48: ["works", "warning"],
  49: ["works", "positive"],
  50: ["alert", "party-1"],
  51: ["laws", "muted"],
  52: ["government", "positive"],
  53: ["government", "warning"],
  54: ["government", "you"],
  55: ["elections", "party-1"],
  56: ["elections", "positive"],
  57: ["elections", "warning"],
  58: ["politics", "you"],
  59: ["politics", "warning"],
  60: ["politics", "party-1"],
  61: ["news", "party-2"],
  62: ["elections", "you"],
  63: ["justice", "critical"],
  64: ["society", "party-1"],
  65: ["alert", "warning"],
  66: ["society", "muted"],
  67: ["government", "you"],
  68: ["news", "you"],
  69: ["diplomacy", "positive"],
  70: ["diplomacy", "critical"],
  71: ["trade", "critical"],
  72: ["trade", "positive"],
  73: ["diplomacy", "warning"],
  74: ["diplomacy", "critical"],
  75: ["diplomacy", "positive"],
  76: ["alert", "warning"],
  77: ["diplomacy", "positive"],
  78: ["defense", "critical"],
  79: ["defense", "warning"],
  80: ["defense", "positive"],
  81: ["government", "critical"],
  82: ["government", "warning"],
  83: ["world", "warning"],
  84: ["world", "critical"],
  85: ["world", "party-1"],
  86: ["laws", "party-1"],
  87: ["laws", "muted"],
  88: ["diplomacy", "party-1"],
  89: ["diplomacy", "warning"],
  90: ["defense", "party-1"],
  91: ["defense", "muted"],
  92: ["energy", "critical"],
  93: ["diplomacy", "positive"],
  94: ["diplomacy", "party-1"],
  95: ["defense", "warning"],
  96: ["energy", "positive"],
  97: ["government", "warning"],
  98: ["news", "critical"],
  99: ["society", "positive"],
  100: ["society", "party-1"],
  101: ["politics", "party-1"],
  102: ["business", "you"],
  103: ["business", "warning"],
  104: ["business", "positive"],
  105: ["education", "you"],
  106: ["education", "positive"],
  107: ["character", "you"],
  108: ["character", "you"],
  109: ["world", "you"],
  110: ["search", "you"],
  111: ["business", "you"],
  112: ["business", "you"],
  113: ["news", "critical"],
  114: ["justice", "warning"],
  115: ["search", "warning"],
  116: ["justice", "critical"],
  117: ["justice", "critical"],
  118: ["laws", "critical"],
  119: ["government", "critical"],
  120: ["government", "critical"],
  121: ["justice", "party-1"],
  122: ["elections", "warning"],
  123: ["defense", "critical"],
  124: ["alert", "critical"],
  125: ["defense", "you"],
  126: ["news", "warning"],
  127: ["news", "party-1"],
  128: ["politics", "you"],
  129: ["justice", "party-1"],
  130: ["government", "party-1"],
  131: ["news", "you"],
  132: ["justice", "critical"],
  133: ["world", "critical"],
  134: ["education", "positive"],
  135: ["business", "warning"],
  136: ["alert", "critical"],
  137: ["environment", "critical"],
  138: ["alert", "critical"],
  139: ["health", "warning"],
  140: ["alert", "critical"],
  141: ["alert", "critical"],
  142: ["health", "critical"],
  143: ["health", "you"],
  144: ["environment", "critical"],
  145: ["trade", "you"],
  146: ["statistics", "critical"],
  147: ["business", "you"],
  148: ["diplomacy", "you"],
  149: ["statistics", "you"],
  150: ["population", "positive"],
  151: ["population", "you"],
  152: ["population", "you"],
  153: ["alert", "warning"],
  154: ["character", "you"],
  155: ["trade", "critical"],
  156: ["trade", "positive"],
  157: ["government", "party-1"],
  158: ["laws", "warning"],
  159: ["alert", "critical"],
  160: ["government", "muted"],
  161: ["defense", "muted"],
  162: ["alert", "critical"],
  163: ["alert", "critical"],
  164: ["environment", "warning"],
  165: ["alert", "critical"],
  166: ["world", "party-2"],
  167: ["science", "party-2"],
  168: ["works", "positive"],
  169: ["economy", "warning"],
  170: ["government", "critical"],
  171: ["diplomacy", "critical"],
  172: ["diplomacy", "positive"],
  173: ["diplomacy", "warning"],
  175: ["defense", "critical"],
  174: ["government", "muted"],
};

function pieces(event: EventInfo, cause?: EventInfo): [string | undefined, string | undefined, string, Tone] {
  const m = i18n.m.news;
  const look = looks[event.kind];
  const told = {
    ...i18n.m.stories,
    ...i18n.m.storiesOfPower,
    ...i18n.m.votes.storiesOfVotes,
    ...i18n.m.affairs.stories,
    ...i18n.m.lives.stories,
    ...i18n.m.institutions.stories,
    ...i18n.m.horizon.stories,
    ...i18n.m.immersion.stories,
  } as Record<number, readonly string[]>;
  if (event.kind === 54) {
    const { acts } = i18n.m.affairs;
    const about = (Object.keys(acts) as (keyof typeof acts)[]).find((name) => event[name] !== null);
    if (about) return [acts[about], told[54]?.[1], ...looks[54]!];
  }
  if (look) return [...pair(told[event.kind] ?? []), ...look];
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

/** The subject of each kind of news, as the engine groups them. */
export function subjectOf(kind: number): Subject | null {
  const first: Record<number, Subject> = {
    2: "elections",
    3: "offices",
    4: "deaths",
    5: "years",
    6: "parliaments",
    12: "rates",
    15: "years",
  };
  if (first[kind]) return first[kind];
  if (kind >= 21 && kind <= 23) return "companies";
  if ((kind >= 28 && kind <= 31) || kind === 92 || kind === 96) return "nature";
  if ([76, 77, 78, 79, 80, 81, 82, 83, 84, 90, 91, 95].includes(kind)) return "conflicts";
  if (kind === 97 || kind === 98) return "government";
  if ([99, 100, 101, 107, 108].includes(kind)) return "lives";
  if (kind === 134 || kind === 135) return "science";
  if ((kind >= 136 && kind <= 141) || kind === 144) return "nature";
  if (kind === 142 || kind === 143) return "society";
  if (kind === 146) return "economy";
  if (kind >= 145) return "mine";
  if (kind === 122) return "races";
  if ([123, 124, 126, 127].includes(kind)) return "secrets";
  if ([125, 128, 130, 131].includes(kind)) return "mine";
  if (kind >= 113) return "justice";
  if (kind >= 102) return "mine";
  if (kind >= 69) return "diplomacy";
  if ((kind >= 37 && kind <= 41) || kind === 51) return "laws";
  if (kind >= 47 && kind <= 49) return "works";
  if ([54, 63, 67, 68].includes(kind)) return "mine";
  if (kind >= 64 && kind <= 66) return "causes";
  if (kind >= 55 && kind <= 62) return "races";
  if (kind >= 42 && kind <= 53) return "government";
  if ((kind >= 7 && kind <= 20) || kind === 36) return "economy";
  return kind >= 24 && kind <= 35 ? "society" : null;
}

/** What is worth telling without being asked. Fiscal years, interest and mayors would hide the rest. */
export const headlines: Subject[] = [
  "elections",
  "offices",
  "deaths",
  "parliaments",
  "economy",
  "companies",
  "society",
  "nature",
  "races",
  "diplomacy",
  "conflicts",
  "justice",
];

/** Where to put the event on the map: the point of the name of its place. */
export function point(event: EventInfo): [number, number] | undefined {
  const info = game.info;
  if (!info || !event.place) return undefined;
  const { kind, id, region } = event.place;
  const at =
    kind === "country" ? info.countries[id]?.label : info.regions[kind === "region" ? id : (region ?? 0)]?.slice(2, 4);
  return at ? [Number(at[0]) / 1e5, Number(at[1]) / 1e5] : undefined;
}
