import { ask } from "../engine/client.ts";
import type { RegimeOrder } from "../engine/regimes.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { circle } from "./circle.svelte.ts";
import { power } from "./power.svelte.ts";
import { tellRefusal } from "./refusal.ts";

/** Touches the rules of the country, or who holds them up. */
export async function rule(order: RegimeOrder, done?: string): Promise<boolean> {
  circle.busy = true;
  try {
    const answer = await ask("rule", order);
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
