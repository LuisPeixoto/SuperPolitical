import { ask } from "../engine/client.ts";
import type { CampaignDetails, CareerDetails, ElectionRules, Step } from "../engine/elections.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { power } from "./power.svelte.ts";

/** The political life of the player: career, campaign and what they can do in them. The engine may refuse any step. */
class Race {
  rules = $state.raw<ElectionRules | null>(null);
  career = $state.raw<CareerDetails | null>(null);
  campaign = $state.raw<CampaignDetails | null>(null);
  /** Whether the engine already answered. Before that, nothing is only not known yet. */
  known = $state(false);
  busy = $state(false);

  async load(): Promise<void> {
    this.rules ??= await ask("electionRules", {});
    await this.refresh();
  }

  async refresh(): Promise<void> {
    this.career = await ask("career", {}).catch(() => null);
    this.campaign = this.career ? await ask("campaign", {}).catch(() => null) : null;
    power.founded = this.career?.founded ?? null;
    this.known = true;
  }

  /** Takes a step and says whether it was taken. A refusal is told with its reason. */
  async step(step: Step, done?: string): Promise<boolean> {
    this.busy = true;
    try {
      const { refused } = await ask("step", step);
      if (refused) {
        toasts.show(i18n.m.power.refusals[refused as keyof typeof i18n.m.power.refusals] ?? refused, {
          tone: "warning",
        });
        return false;
      }
      await Promise.all([this.refresh(), power.refresh()]);
      power.changed += 1;
      if (done) toasts.show(done, { tone: "positive" });
      return true;
    } finally {
      this.busy = false;
    }
  }
}

export const race = new Race();
