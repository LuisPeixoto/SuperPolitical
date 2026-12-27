import type { Quest } from "../engine/expansion.ts";
import { fill, i18n } from "../i18n/index.svelte.ts";
import { format, game } from "../stores/game.svelte.ts";
import { blocOf } from "./affairs.ts";
import { told } from "./horizon.ts";

const WARMING = 7;

/** What a goal of a scenario asks, in words. */
export function aimText(aim: Quest["aims"][number]): string {
  const { kinds } = i18n.m.expansion.editor;
  const f = format();
  const value = aim.kind === WARMING ? f.number(aim.value / 1000, 1) : f.percent(aim.value / 10, 1);
  const text = fill(kinds[aim.kind] ?? "", { value, bloc: told(blocOf(aim.bloc)) });
  return aim.country ? `${text}: ${game.name(aim.country)}` : text;
}

/** How often a day passes in a shared world. */
export function paceText(seconds: number): string {
  const m = i18n.m.expansion.shared;
  const f = format();
  if (seconds === 12_342) return i18n.m.ways.room.week;
  const time =
    seconds >= 3600
      ? f.plural(m.hours, Math.round(seconds / 3600))
      : seconds >= 60
        ? f.plural(m.minutes, Math.round(seconds / 60))
        : f.plural(m.seconds, seconds);
  return fill(m.pace, { time });
}
