import { ask } from "../engine/client.ts";
import type { Tale } from "../engine/story.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { game } from "./game.svelte.ts";
import { power } from "./power.svelte.ts";
import { race } from "./race.svelte.ts";
import { tellRefusal } from "./refusal.ts";

/** What the player does with people and with what they want. A screen that shows any of it asks again when `changed` moves. */
class Circle {
  changed = $state(0);
  busy = $state(false);

  /** Reading this inside an effect makes it run again after each day and after each thing done. */
  follow(): void {
    void [game.day, this.changed];
  }

  async do(tale: Tale, done?: string): Promise<boolean> {
    if (this.busy) return false;
    this.busy = true;
    try {
      const answer = await ask("tale", tale);
      if (answer.refused) {
        tellRefusal(answer);
        return false;
      }
      await Promise.all([power.refresh(), race.refresh()]).catch(() => {});
      this.changed += 1;
      if (done) toasts.show(done, { tone: "positive" });
      return true;
    } finally {
      this.busy = false;
    }
  }
}

export const circle = new Circle();
