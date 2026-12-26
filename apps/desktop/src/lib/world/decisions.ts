import type { Act, DecisionInfo, MetricName } from "../engine/government.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { format } from "../stores/game.svelte.ts";
import { bodyName, lawName, workName } from "../stores/power.svelte.ts";
import type { Tone } from "../ui/types.ts";

/** What was done, in words. */
export function actText(act: Act): string {
  const texts = i18n.m.decisions.acts;
  return fill(texts[act.do] ?? act.do, {
    law: "law" in act ? lawName(act.law) : "",
    body: "body" in act ? bodyName(act.body) : "",
    work: act.do === "build" ? workName(act.work) : "",
  });
}

export type Group = "laws" | "money" | "people" | "works";
export function groupOf(act: Act): Group {
  if (["build", "unblock"].includes(act.do)) return "works";
  if (["budget", "divide", "offer", "negotiate", "answer"].includes(act.do)) return "money";
  if (
    ["search", "appoint", "dismiss", "power", "create", "merge", "close", "invite", "expel", "mediate"].includes(act.do)
  )
    return "people";
  return "laws";
}

/** Votes are counted, reputation has a hundred points, and everything else is in millionths. */
export function metricText(metric: MetricName, value: number): string {
  if (metric === "nothing") return "";
  const f = format();
  const name = i18n.m.decisions.metrics[metric];
  const amount =
    metric === "votes"
      ? f.signed(value, 0)
      : metric === "fame" || metric === "service"
        ? f.signed(value / 10)
        : metric === "violence"
          ? f.signed(value / 100)
          : f.signed(value / 10_000);
  return `${name} ${amount}`;
}

const worse = new Set<MetricName>(["inflation", "idle", "debt", "violence"]);
/** Whether it went as it was meant to: the direction counts more than the size. */
export function verdict(one: DecisionInfo): "right" | "mixed" | "wrong" | "waiting" | "none" {
  if (one.metric === "nothing") return "none";
  if (one.seen === null) return "waiting";
  if (one.expected === 0) {
    const good = one.seen * (worse.has(one.metric) ? -1 : 1);
    return good > 0 ? "right" : good < 0 ? "mixed" : "right";
  }
  const share = one.seen / one.expected;
  return share > 0.5 ? "right" : share > -0.2 ? "mixed" : "wrong";
}
export const verdictTone: Record<ReturnType<typeof verdict>, Tone> = {
  right: "positive",
  mixed: "warning",
  wrong: "critical",
  waiting: "muted",
  none: "muted",
};
