import { ask } from "../engine/client.ts";
import type { PlanetOrder, WarOrder } from "../engine/far.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { circle } from "./circle.svelte.ts";
import { power } from "./power.svelte.ts";
import { tellRefusal } from "./refusal.ts";

async function send(work: () => Promise<{ event?: number; refused?: string }>, done?: string): Promise<boolean> {
  circle.busy = true;
  try {
    const answer = await work();
    if (answer.refused) {
      tellRefusal(answer);
      return false;
    }
    await power.refresh();
    circle.changed += 1;
    if (done) toasts.show(done, { tone: "positive" });
    return true;
  } finally {
    circle.busy = false;
  }
}

/** Decides something about a war, about bread at home or about a light on a screen. */
export const command = (order: WarOrder, done?: string) => send(() => ask("command", order), done);
/** Decides something that is not for this year. */
export const decideFar = (order: PlanetOrder, done?: string) => send(() => ask("decideFar", order), done);
