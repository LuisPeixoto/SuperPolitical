import type { LayerName } from "../engine/types.ts";
import { scaleSteps } from "../tokens.ts";

/** More of these is worse, so their colours go the other way. */
const harmful: ReadonlySet<LayerName> = new Set([
  "poverty",
  "inequality",
  "idle",
  "violence",
  "energy",
  "environment",
  "safety",
]);
export const scaleOf = (layer: LayerName): "risk" | "approval" => (harmful.has(layer) ? "risk" : "approval");

/** What a municipality lives from, as the engine numbers it from 1 (MAP-07). */
export const areaTones = ["positive", "ink", "warning", "party-1", "critical"] as const;

/** The limits between the five steps of a layer, so that each one has about the same number of territories. */
export function limits(values: Float32Array): number[] {
  const known = [...values].filter((value) => value >= 0).sort((a, b) => a - b);
  if (known.length === 0) return [];
  const steps = scaleSteps.approval;
  return Array.from({ length: steps - 1 }, (_, i) => known[Math.floor((known.length * (i + 1)) / steps)]!);
}

/** The step of a value, from 1 to 5. Zero is a territory without the value. */
export function step(value: number, between: readonly number[]): number {
  if (value < 0 || between.length === 0) return 0;
  let at = 1;
  while (at <= between.length && value >= between[at - 1]!) at += 1;
  return at;
}

export function steps(values: Float32Array, between: readonly number[]): Uint8Array {
  return Uint8Array.from(values, (value) => step(value, between));
}
