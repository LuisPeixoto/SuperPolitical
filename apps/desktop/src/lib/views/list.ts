import type { View } from "../self-check.ts";
import { parts, screenNames } from "./parts.ts";

const [smallest, laptop, reference, wide, large] = [
  [1280, 720],
  [1440, 900],
  [1920, 1080],
  [2560, 1080],
  [3840, 2160],
] as const;

/** The screens of an open game. The numbers are Brazil, Rio de Janeiro, Campos dos Goytacazes and somebody who governs a city. */
const inGame = [
  "/world",
  "/country/30",
  "/region/380",
  "/city/9467",
  "/news",
  "/history",
  "/person/6605",
  "/me",
  "/observer",
  "/search",
  "/games",
  "/economy",
  "/bank",
  "/trade",
  "/budget",
  "/companies",
  "/society",
  "/services",
  "/safety",
  "/migration",
  "/indicator/inflation",
  "/indicator/approval",
  "/cabinet",
  "/ministries/4",
  "/laws/40",
  "/vote",
  "/works",
  "/crisis",
  "/state/380",
  "/hall/9467",
  "/council",
  "/parties",
  "/decisions",
  "/month",
  "/electorate",
  "/campaign",
  "/debate",
  "/count",
  "/transition",
  "/found",
  "/career",
  "/movements",
  "/press",
  "/reports",
  "/fall",
];

/** Every address of the app and the sizes in which it must fit. The self check and the tests go through this list. */
export const views: readonly View[] = [
  ...["/", "/settings"].map((route) => ({ route, sizes: [smallest, laptop, reference, wide, large] })),
  { route: "/new", sizes: [smallest, laptop, reference, wide, large], game: true },
  ...inGame.map((route) => ({ route, sizes: [smallest, laptop, reference, wide, large], game: true })),
  ...parts.map((name) => ({ route: `/gallery/${name}`, sizes: [smallest, reference] })),
  ...screenNames.map((name) => ({
    route: `/gallery/screens/${name}`,
    sizes: [smallest, laptop, reference, wide, large],
  })),
];
