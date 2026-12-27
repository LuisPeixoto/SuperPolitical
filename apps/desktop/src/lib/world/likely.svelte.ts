import { i18n } from "../i18n/index.svelte.ts";
import { format } from "../stores/game.svelte.ts";

/** How the player wants to read: the exact number of every chance, and the lines said out loud. Set by the settings. */
export const chances = $state({ exact: false, voice: false });

/** Where each word begins. A word always means the same, in every screen. */
const steps = [15, 40, 65, 90] as const;

/** How likely something is, in the five words of the game, or in percent for who prefers it. */
export function likely(chance: number): string {
  if (chances.exact) return format().percent(chance);
  return i18n.m.play.likely[steps.filter((from) => chance >= from).length]!;
}

/** The middle of the word, so that a bar does not say what the word keeps. */
export const roughly = (chance: number): number =>
  chances.exact ? chance : [8, 28, 52, 78, 95][steps.filter((from) => chance >= from).length]!;
