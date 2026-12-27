import { ask } from "../engine/client.ts";
import type { Deed, WorkRules } from "../engine/lives.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { game } from "./game.svelte.ts";
import { power } from "./power.svelte.ts";
import { race } from "./race.svelte.ts";

/** What the player does with their own life and with the people around them. The engine may refuse any of it. */
class Life {
  rules = $state.raw<WorkRules | null>(null);
  /** A life ended, and somebody has to be chosen to go on. */
  waiting = $state(false);
  busy = $state(false);

  async load(): Promise<void> {
    this.rules ??= await ask("workRules", {});
    if (game.pulse.mode !== "career") return void (this.waiting = false);
    this.waiting = await ask("life", {})
      .then((life) => life.waiting)
      .catch(() => false);
  }

  async do(deed: Deed, done?: string): Promise<boolean> {
    this.busy = true;
    try {
      const { refused } = await ask("liveOn", deed);
      if (refused) {
        toasts.show(i18n.m.power.refusals[refused as keyof typeof i18n.m.power.refusals] ?? refused, {
          tone: "warning",
        });
        return false;
      }
      await Promise.all([power.refresh(), race.refresh(), this.load()]);
      power.changed += 1;
      if (done) toasts.show(done, { tone: "positive" });
      return true;
    } finally {
      this.busy = false;
    }
  }
}

export const life = new Life();
