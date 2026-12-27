import { ask } from "../engine/client.ts";
import type { InstitutionRules, Measure } from "../engine/institutions.ts";
import { tellRefusal } from "./refusal.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { power } from "./power.svelte.ts";
import { race } from "./race.svelte.ts";

/** What the player does with courts, the press, the network, groups and secrets. The engine may refuse any of it. */
class InstitutionStore {
  rules = $state.raw<InstitutionRules | null>(null);
  busy = $state(false);

  async load(): Promise<void> {
    this.rules ??= await ask("institutionRules", {});
  }

  /** Does something and says whether it was done. A refusal is told with its reason. */
  async do(measure: Measure, done?: string): Promise<boolean> {
    this.busy = true;
    try {
      const answer = await ask("measure", measure);
      if (answer.refused) {
        tellRefusal(answer);
        return false;
      }
      await Promise.all([power.refresh(), race.refresh()]);
      power.changed += 1;
      if (done) toasts.show(done, { tone: "positive" });
      return true;
    } finally {
      this.busy = false;
    }
  }
}

export const institutions = new InstitutionStore();
