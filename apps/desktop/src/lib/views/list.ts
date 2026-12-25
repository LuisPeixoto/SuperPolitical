import type { View } from "../self-check.ts";
import { parts, screenNames } from "./parts.ts";

const [smallest, laptop, reference, wide, large] = [
  [1280, 720],
  [1440, 900],
  [1920, 1080],
  [2560, 1080],
  [3840, 2160],
] as const;

/** Every address of the app and the sizes in which it must fit. The self check and the tests go through this list. */
export const views: readonly View[] = [
  ...["/", "/settings"].map((route) => ({ route, sizes: [smallest, laptop, reference, wide, large] })),
  ...parts.map((name) => ({ route: `/gallery/${name}`, sizes: [smallest, reference] })),
  ...screenNames.map((name) => ({
    route: `/gallery/screens/${name}`,
    sizes: [smallest, laptop, reference, wide, large],
  })),
];
