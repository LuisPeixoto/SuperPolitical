import { ask } from "../engine/client.ts";
import type { InstitutionRules, Measure } from "../engine/institutions.ts";
import { i18n } from "../i18n/index.svelte.ts";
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
      const { refused } = await ask("measure", measure);
      if (refused) {
        toasts.show(i18n.m.power.refusals[refused as keyof typeof i18n.m.power.refusals] ?? refused, {
          tone: "warning",
        });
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
