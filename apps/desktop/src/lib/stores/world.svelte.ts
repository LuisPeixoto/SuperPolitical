import type { ViewName } from "../map/terrain.ts";
import type { Move, WorldRules } from "../engine/affairs.ts";
import { ask } from "../engine/client.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { game } from "./game.svelte.ts";
import { power } from "./power.svelte.ts";

/** What the player does with other countries, with the forces and with the energy of theirs. The engine may refuse any of it. */
class World {
  rules = $state.raw<WorldRules | null>(null);
  busy = $state(false);
  /** How the land looks, in every map of the world. */
  look = $state<ViewName>("political");
  /** Regions that somebody else governs today. Without a country, the region says it is one. */
  controls = $state.raw<ReadonlyMap<number, number | null>>(new Map());

  async load(): Promise<void> {
    this.rules ??= await ask("worldRules", {});
    const { controls } = await ask("changes", {});
    if (controls.length || this.controls.size) this.controls = new Map(controls);
  }

  /** Whether the player answers for the foreign policy of a country. */
  governs(country: number): boolean {
    return game.home === country && power.office?.level === "nation" && power.office.governs;
  }

  /** Does something and says whether it was done. A refusal is told with its reason. */
  async deal(move: Move, done?: string): Promise<boolean> {
    this.busy = true;
    try {
      const { refused } = await ask("deal", move);
      if (refused) {
        toasts.show(i18n.m.power.refusals[refused as keyof typeof i18n.m.power.refusals] ?? refused, {
          tone: "warning",
        });
        return false;
      }
      await power.refresh();
      power.changed += 1;
      if (done) toasts.show(done, { tone: "positive" });
      return true;
    } finally {
      this.busy = false;
    }
  }
}

export const world = new World();
