import type { Both } from "../engine/far.ts";
import { i18n } from "../i18n/index.svelte.ts";

/** A sentence of the data of the game, in the language of the player. */
export const inBoth = (text: Both): string => (i18n.language === "en" ? text.en : text.pt);
