import type { ScreenName } from "../demo/data.ts";

/** The pages of the gallery, in the order they are shown. */
export const parts = [
  "foundations",
  "actions",
  "fields",
  "surfaces",
  "text",
  "lists",
  "people",
  "progress",
  "charts",
  "politics",
  "map",
  "states",
  "screens",
] as const;
export type PartName = (typeof parts)[number];
export const screenNames: readonly ScreenName[] = ["world", "laws", "floor-vote", "companies", "profile", "settings"];
