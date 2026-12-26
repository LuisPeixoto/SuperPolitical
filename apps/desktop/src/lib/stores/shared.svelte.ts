import { wish } from "../engine/client.ts";
import type { Room, Wish, Worlds } from "../engine/expansion.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { game } from "./game.svelte.ts";
import { power } from "./power.svelte.ts";

/** The shared worlds this player knows, and the one they are in (MOD-07). */
class Shared {
  worlds = $state.raw<Worlds>({ now: null, all: [], hosting: null });
  room = $state.raw<Room | null>(null);
  busy = $state(false);

  async load(): Promise<void> {
    this.worlds = await wish<Worlds>({ table: "worlds" }).catch(() => this.worlds);
  }

  async look(): Promise<void> {
    if (this.worlds.now === null) return void (this.room = null);
    try {
      this.room = await wish<Room>({ table: "room" });
    } catch {
      // Without an answer, what was seen last stays. The next look asks again.
    }
  }

  /** Does something and says in words when it cannot be done. */
  async ask(asked: Wish, done?: string): Promise<boolean> {
    this.busy = true;
    try {
      const told = await wish<{ refused?: string } | null>(asked);
      if (told?.refused) throw new Error(told.refused);
      if (done) toasts.show(done, { tone: "positive" });
      await this.look();
      return true;
    } catch (error) {
      const why = (error as Error).message;
      const { refusals } = i18n.m.power;
      toasts.show(i18n.m.expansion.shared.errors[why] ?? refusals[why as keyof typeof refusals] ?? why, {
        tone: "warning",
      });
      return false;
    } finally {
      this.busy = false;
    }
  }

  /** The questions go to another world from now on, so nothing of the one before is left on the screens. */
  async move(asked: Wish): Promise<boolean> {
    const moved = await this.ask(asked);
    await this.load();
    if (moved) {
      game.forget();
      power.changed += 1;
      this.room = null;
      await this.look();
    }
    return moved;
  }
}

export const shared = new Shared();
