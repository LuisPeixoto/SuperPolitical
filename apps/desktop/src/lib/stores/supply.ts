import { ask } from "../engine/client.ts";
import type { SupplyOrder } from "../engine/supply.ts";
import { toasts } from "../ui/toasts.svelte.ts";
import { circle } from "./circle.svelte.ts";
import { power } from "./power.svelte.ts";
import { tellRefusal } from "./refusal.ts";

/** Does something about prices, about the machine of the State or about what lives outside of it. */
export async function provide(order: SupplyOrder, done: string): Promise<boolean> {
  circle.busy = true;
  try {
    const answer = await ask("provide", order);
    if (answer.refused) {
      tellRefusal(answer);
      return false;
    }
    await power.refresh();
    circle.changed += 1;
    toasts.show(done, { tone: "positive" });
    return true;
  } finally {
    circle.busy = false;
  }
}
