import type { RefusalName } from "../engine/government.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { toasts } from "../ui/toasts.svelte.ts";

/** What the engine says when something cannot be done: the reason and, for political strength, how much was missing. */
export interface Refused {
  refused?: string;
  needs?: number;
  has?: number;
}

/** Where what is missing can be found, for the refusals that have such a place. */
const ways: Partial<Record<RefusalName, keyof typeof i18n.m.play.goThere>> = {
  noOffice: "career",
  noParty: "parties",
  notWanted: "parties",
  noMoney: "budget",
  already: "vote",
};

/** Says why not and what to do about it. It stays longer than good news, because there is more to read. */
export function tellRefusal({ refused, needs = 0, has = 0 }: Refused): void {
  if (!refused) return;
  const name = refused as RefusalName;
  const why = i18n.m.power.refusals[name];
  if (!why) return void toasts.show(refused, { tone: "warning" });
  const how = name === "noCapital" && !needs ? "" : fill(i18n.m.play.how[name], { needs, has });
  const way = ways[name];
  const action = way && { label: i18n.m.play.goThere[way], run: () => void (location.hash = `/${way}`) };
  toasts.show(`${why} ${how}`.trim(), { tone: "warning", action }, 12);
}
