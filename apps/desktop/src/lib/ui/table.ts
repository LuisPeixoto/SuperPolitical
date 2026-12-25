import type { Snippet } from "svelte";
import type { Tone } from "./types.ts";

export interface Column<Row> {
  key: string;
  label: string;
  /** Share of the width, in percent. */
  width: number;
  align?: "left" | "right";
  text: (row: Row) => string;
  tone?: (row: Row) => Tone | undefined;
  /** Makes the column sortable by this value. */
  sort?: (row: Row) => number | string;
  icon?: Snippet<[Row]>;
}
