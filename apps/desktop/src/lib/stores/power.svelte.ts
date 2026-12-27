import { ask } from "../engine/client.ts";
import type { FoundingInfo } from "../engine/elections.ts";
import type { Act, LawRule, OfficeDetails, RulesInfo, Texts } from "../engine/government.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { tellRefusal } from "./refusal.ts";
import { toasts } from "../ui/toasts.svelte.ts";

/** What the player can decide. It never says yes by itself: every action goes to the engine, which may refuse it. */
class Power {
  rules = $state.raw<RulesInfo | null>(null);
  office = $state.raw<OfficeDetails | null>(null);
  /** The party the player founded, whose name is in the game and not in the rules. */
  founded = $state.raw<FoundingInfo | null>(null);
  /** Goes up when the player decides something, so the screens ask again. */
  changed = $state(0);
  /** Whether the engine already answered. Before that, nothing is only not known yet. */
  known = $state(false);
  busy = $state(false);

  async load(): Promise<void> {
    this.rules ??= await ask("rules", {});
    await this.refresh();
  }

  async refresh(): Promise<void> {
    this.office = await ask("office", {}).catch(() => null);
    this.known = true;
  }

  can(name: string): boolean {
    return this.office?.powers.includes(name) ?? false;
  }

  /** Does something and says whether it was done. A refusal is told with its reason. */
  async act(act: Act, done?: string): Promise<boolean> {
    this.busy = true;
    try {
      const answer = await ask("act", act);
      if (answer.refused) {
        tellRefusal(answer);
        return false;
      }
      await this.refresh();
      this.changed += 1;
      if (done) toasts.show(done, { tone: "positive" });
      return true;
    } finally {
      this.busy = false;
    }
  }

  law(number: number): LawRule | undefined {
    return this.rules?.laws.find((law) => law.number === number);
  }
}

export const power = new Power();

/** A text of the rules in the language of the player. */
export const said = (texts: Texts | undefined): string =>
  texts ? (i18n.language === "pt-BR" ? texts.pt : texts.en) : "";
export const lawName = (number: number | null): string => said(power.law(number ?? -1)?.name);
export const bodyName = (number: number | null): string =>
  said(power.rules?.bodies.find((body) => body.number === number)?.name);
export const workName = (number: number | null): string =>
  said(power.rules?.works.find((work) => work.number === number)?.name);
const FOUNDED = 99;
export const partyName = (kind: number | null): string =>
  (kind === FOUNDED && power.founded?.name) || said(power.rules?.parties.find((party) => party.number === kind)?.name);
export const partyShort = (kind: number): string =>
  (kind === FOUNDED && power.founded?.short) ||
  said(power.rules?.parties.find((party) => party.number === kind)?.short);
export const officeName = (id: string | null | undefined): string =>
  said(power.rules?.offices.find((office) => office.id === id)?.name);
