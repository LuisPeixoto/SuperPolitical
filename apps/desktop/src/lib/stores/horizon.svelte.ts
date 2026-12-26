import { ask } from "../engine/client.ts";
import type { Custom, HorizonRules, Plan, Venture } from "../engine/horizon.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { life } from "./life.svelte.ts";
import { power } from "./power.svelte.ts";
import { race } from "./race.svelte.ts";

/** What the player decides about science, nature, money and a company. The engine may refuse any of it. */
class Horizon {
  rules = $state.raw<HorizonRules | null>(null);
  busy = $state(false);

  async load(): Promise<void> {
    this.rules ??= await ask("horizonRules", {});
  }

  plan(plan: Plan, done?: string): Promise<boolean> {
    return this.answer(ask("planAhead", plan), done);
  }

  venture(venture: Venture, done?: string): Promise<boolean> {
    return this.answer(ask("venture", venture), done);
  }

  custom(custom: Custom, done?: string): Promise<boolean> {
    return this.answer(ask("custom", custom), done);
  }

  future(body: number, topic: number, done?: string): Promise<boolean> {
    return this.answer(ask("askAdviser", { ask: "future", body, topic }), done);
  }

  /** Waits for the answer and says whether it was done. A refusal is told with its reason. */
  private async answer(asked: Promise<{ refused?: string }>, done?: string): Promise<boolean> {
    this.busy = true;
    try {
      const { refused } = await asked;
      if (refused) {
        const { refusals } = i18n.m.power;
        toasts.show(refusals[refused as keyof typeof refusals] ?? refused, { tone: "warning" });
        return false;
      }
      await Promise.all([power.refresh(), race.refresh(), life.load()]);
      power.changed += 1;
      if (done) toasts.show(done, { tone: "positive" });
      return true;
    } catch (error) {
      toasts.show((error as Error).message, { tone: "critical" });
      return false;
    } finally {
      this.busy = false;
    }
  }
}

export const horizon = new Horizon();
