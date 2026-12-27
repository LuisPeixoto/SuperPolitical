import type { Backend } from "./backend.ts";
import { ask } from "./engine/client.ts";
import { drawn } from "./map/WorldMap.svelte";
import { measure, measureFont, type Fault } from "./measure.ts";

export interface View {
  /** The address after `#`. */
  route: string;
  sizes: readonly (readonly [number, number])[];
  /** It needs an open game. */
  game?: boolean;
}

/** The browser tests measure every size. Here the question is whether this webview draws like that one, so the ends of a common screen are enough. */
const SIZES = [
  [1280, 720],
  [1920, 1080],
] as const;
/** The program gives up a little after this, and then nobody would know how far it went. */
const PATIENCE = 390_000;

const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** A window of an exact size inside the real one, where the app runs as it does for a player. */
function open([width, height]: readonly [number, number]): HTMLIFrameElement {
  const frame = document.createElement("iframe");
  frame.style.cssText = `position:fixed;left:0;top:0;border:0;width:${width}px;height:${height}px;visibility:hidden`;
  frame.src = `${location.pathname}#/`;
  document.body.append(frame);
  return frame;
}

/** Goes from the screen before to this one, waits for what it asked the engine, and measures it. */
async function look(frame: HTMLIFrameElement, route: string): Promise<Fault[]> {
  const until = async (done: (doc: Document) => boolean) => {
    for (let tries = 0; tries < 300; tries += 1) {
      const doc = frame.contentDocument;
      if (doc && done(doc)) return doc;
      await pause(50);
    }
    return null;
  };
  await until((doc) => doc.documentElement.dataset.ready !== undefined);
  frame.contentWindow!.location.hash = route;
  // A screen that is only for who plays sends an observer somewhere else, and then that is what is measured.
  const here = () => frame.contentWindow!.location.hash.slice(1);
  const doc = await until(
    (doc) => doc.documentElement.dataset.ready === here() && !doc.querySelector("[data-waiting]"),
  );
  if (!doc) {
    const root = frame.contentDocument!.documentElement;
    const { ready, asking } = root.dataset;
    const detail = `the view did not open in 15 seconds. It is in ${here()}, drew ${ready} and waits for: ${asking || "nothing"}`;
    return [{ kind: "outside", where: route, detail }];
  }
  await doc.fonts.ready;
  const map = await until((doc) => !doc.querySelector("[data-map]:not([data-ready])"));
  return [
    ...measureFont(doc),
    ...measure(doc),
    ...(map ? [] : [{ kind: "image" as const, where: route, detail: "the map was not drawn in 15 seconds" }]),
  ];
}

/** A short life of a game, inside the real app: create, live a year, save, close, open again and find everything in its place. */
async function journey(): Promise<string[]> {
  const START = Date.UTC(2026, 0, 1) / 864e5;
  const wait = async () => {
    for (let tries = 0; tries < 1200; tries += 1) {
      const pulse = await ask("pulse", {});
      if (!pulse.advancing) return pulse;
      await pause(50);
    }
    throw new Error("a year took more than a minute");
  };
  const begin = performance.now();
  const { id } = await ask("create", { seed: "self check", start: START, player: null, forward: false });
  const created = performance.now();
  await ask("clock", { advance: "year" });
  const lived = (await wait()).day;
  const passed = performance.now();
  await ask("close", {});
  const again = await ask("open", { id: id! });
  const { faults, events } = await ask("check", {});
  if (lived !== START + 365 || again.day !== lived)
    throw new Error(`it lived until ${lived} and opened in ${again.day}`);
  if (faults.length) throw new Error(faults.slice(0, 3).join("; "));
  const seconds = (from: number, to: number) => ((to - from) / 1000).toFixed(1);
  return [
    `ok a world in ${seconds(begin, created)} s, a year in ${seconds(created, passed)} s, closed and opened again with ${events} events`,
  ];
}

/** Counts the frames of the window until it is told to stop. */
function count(): () => { rate: number; longest: number } {
  const start = performance.now();
  let [last, frames, longest, on] = [start, 0, 0, true];
  const frame = () => {
    const now = performance.now();
    longest = Math.max(longest, now - last);
    [last, frames] = [now, frames + 1];
    if (on) requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  return () => {
    on = false;
    const now = performance.now();
    return { rate: Math.round((frames * 1000) / (now - start)), longest: Math.round(Math.max(longest, now - last)) };
  };
}

async function show(route: string) {
  drawn.clear();
  location.hash = route;
  for (let tries = 0; tries < 300; tries += 1) {
    if (drawn.size) return [...drawn][0]!;
    await pause(100);
  }
  throw new Error(`the map of ${route} was not drawn in the window of the app`);
}

/** The window as somebody uses it: from the planet to Campos dos Goytacazes while the days pass, and then years of observer mode. */
async function lookAround(years: number): Promise<string[]> {
  const lines: string[] = [];
  const opening = performance.now();
  const map = await show("/world");
  lines.push(`ok the first map was drawn in ${Math.round(performance.now() - opening)} ms`);
  await ask("clock", { speed: 5 });
  const stops = [
    { name: "planet", center: [-20, 10], zoom: 1.5 },
    { name: "Brazil", center: [-52, -14], zoom: 4 },
    { name: "Rio de Janeiro", center: [-42.6, -22.2], zoom: 7 },
    { name: "Campos dos Goytacazes", center: [-41.33, -21.75], zoom: 9.5 },
  ] as const;
  map.jumpTo({ center: [...stops[0].center], zoom: stops[0].zoom });
  for (const [at, { name, center, zoom }] of stops.entries()) {
    const from = { ...map.getCenter(), zoom: map.getZoom() };
    const stop = count();
    const start = performance.now();
    for (let part = 0; part < 1;) {
      part = Math.min(1, (performance.now() - start) / 2500);
      const between = (a: number, b: number) => a + (b - a) * part;
      // The first stop is the planet turning, because the camera is already there.
      const x = at ? between(from.lng, center[0]) : between(center[0], center[0] + 60);
      map.jumpTo({ center: [x, between(from.lat, center[1])], zoom: between(from.zoom, zoom) });
      await new Promise(requestAnimationFrame);
    }
    const { rate, longest } = stop();
    lines.push(`ok towards ${name}: ${rate} frames per second, the longest took ${longest} ms`);
  }
  await ask("clock", { speed: 0 });

  await show("/observer");
  const first = (await ask("pulse", {})).day!;
  const wanted = Math.round(years * 365.25);
  const [begin, stop] = [performance.now(), count()];
  await ask("clock", { speed: 1000 });
  let lived = 0;
  for (let [last, quiet] = [0, 0]; lived < wanted; last = lived) {
    await pause(250);
    lived = (await ask("pulse", {})).day! - first;
    quiet = lived === last ? quiet + 1 : 0;
    if (quiet > 80) throw new Error(`the world stopped after ${lived} days of observer mode`);
  }
  const { rate, longest } = stop();
  const [{ faults }] = [await ask("clock", { speed: 0 }).then(() => ask("check", {}))];
  if (faults.length) throw new Error(faults.slice(0, 3).join("; "));
  // Without a graphics card a frame can be slow. A window that does not answer for seconds is another thing.
  const verdict = longest > 3000 ? "FAIL" : "ok";
  const seconds = Math.round((performance.now() - begin) / 1000);
  lines.push(
    `${verdict} ${lived} days in observer mode in ${seconds} s: ${rate} frames per second, the longest took ${longest} ms`,
  );
  return lines;
}

export async function selfCheck(backend: Backend, views: readonly View[], years: number): Promise<void> {
  const lines = [`webview: ${navigator.userAgent}`, `window: ${innerWidth} × ${innerHeight} at ${devicePixelRatio}x`];
  let faults = 0;
  try {
    await document.fonts.ready;
    lines.push(...(await journey()));
    for (const size of SIZES) {
      const frame = open(size);
      try {
        for (const { route } of views) {
          if (performance.now() > PATIENCE) throw new Error(`the time was over before ${route}`);
          const began = performance.now();
          const found = await look(frame, route);
          faults += found.length;
          lines.push(
            `${found.length ? "FAIL" : "ok"} ${route} ${size.join(" × ")} in ${Math.round(performance.now() - began)} ms`,
            ...found.slice(0, 12).map((f) => `  ${f.kind}: ${f.where}: ${f.detail}`),
          );
        }
      } finally {
        frame.remove();
      }
    }
    lines.push(`every screen was measured in ${Math.round(performance.now() / 1000)} s`);
    const seen = await lookAround(years);
    faults += seen.filter((line) => line.startsWith("FAIL")).length;
    lines.push(...seen);
  } catch (error) {
    faults += 1;
    lines.push(`FAIL ${error instanceof Error ? `${error.message}\n${error.stack ?? ""}` : String(error)}`);
  }
  lines.push(faults ? `${faults} faults` : "ready");
  await backend.finishSelfCheck(faults === 0, `${lines.join("\n")}\n`);
}
