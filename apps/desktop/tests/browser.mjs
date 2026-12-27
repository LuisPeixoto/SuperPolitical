// What the browser tests share: the built interface served locally, and one Chrome to open it.
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import ts from "typescript";
import { preview } from "vite";

export const here = dirname(fileURLToPath(import.meta.url));
export const root = resolve(here, "../../..");

/** The program that answers the interface with the real world: `cargo build --release -p sp-server --example serve`. */
const program = process.env.SUPERPOLITICAL_SERVE;

const load = (path) =>
  ts.transpileModule(readFileSync(resolve(here, "../src/lib", path), "utf8"), {
    compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
  }).outputText;
const data = (code) => `data:text/javascript;base64,${Buffer.from(code).toString("base64")}`;
const partsUrl = data(load("views/parts.ts"));
/** The same list of screens and sizes the app uses to check itself. */
const { views: all } = await import(data(load("views/list.ts").replace(/from "\.\/parts\.ts"/, `from "${partsUrl}"`)));
// Without the engine only the parts of the kit can be seen. The pipeline always has it.
const known = program ? all : all.filter((view) => !view.game);
/** `ONLY=/laws,/vote` looks at a few screens, for who is working on them. The pipeline looks at all of them. */
const only = process.env.ONLY?.split(",");
const [part, parts] = (process.env.PART || "1/1").split("/").map(Number);
export const views = (only ? known.filter((view) => only.includes(view.route)) : known).filter(
  // `PART=2/3` is the second of three shares, for computers that work side by side.
  (_, at) => at % parts === part - 1,
);
const measureCode = load("measure.ts").replace(/^export /gm, "");

/** Serves the interface with the engine behind it and, when there is a game to look at, a world two years old. */
async function serve() {
  if (!program) {
    const server = await preview({
      root: resolve(here, ".."),
      logLevel: "error",
      preview: { port: 0, host: "127.0.0.1" },
    });
    return { address: server.resolvedUrls.local[0], stop: () => server.httpServer.close() };
  }
  const games = mkdtempSync(resolve(tmpdir(), "superpolitical-"));
  const child = spawn(program, [resolve(here, "../dist"), games, "0"], { stdio: ["ignore", "pipe", "inherit"] });
  const address = await new Promise((found, failed) => {
    child.stdout.once("data", (text) => found(`${String(text).trim()}/`));
    child.once("exit", () => failed(new Error("the engine of the tests did not start")));
  });
  return {
    address,
    stop() {
      child.kill();
      rmSync(games, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
    },
  };
}

/** Asks the engine behind the interface. */
export async function ask(address, name, question = {}) {
  const answer = await fetch(`${address}engine/${name}`, {
    method: "POST",
    headers: { "x-superpolitical": "1" },
    body: JSON.stringify(question),
  });
  if (!answer.ok) throw new Error(`${name}: ${await answer.text()}`);
  return answer.json();
}

async function advance(address, step) {
  await ask(address, "clock", { advance: step });
  while ((await ask(address, "pulse")).advancing) await new Promise((done) => setTimeout(done, 50));
}

/** A game where the player changes the world by hand: `OFFICE=free`. */
const FREE = "free";
/** A world with other people in it, open on this computer only: `OFFICE=shared`. */
const SHARED = "shared";
/** Opens the game to others and brings three people, who talk and propose something. */
async function invite(address) {
  const wish = async (asked) => {
    const answer = await fetch(`${address}worlds`, {
      method: "POST",
      headers: { "x-superpolitical": "1" },
      body: JSON.stringify(asked),
    });
    if (!answer.ok) throw new Error(`${asked.table}: ${await answer.text()}`);
    return answer.json();
  };
  const code = "floresta-azul";
  const { countries } = await ask(address, "data");
  const found = await wish({ table: "host", name: "Terça do poder", code, most: 12, me: "marina", near: false });
  const guest = async (path, token, body) => {
    const answer = await fetch(`http://${found.hosting.address}${path}`, {
      method: "POST",
      headers: { authorization: `Bearer ${token}` },
      body: JSON.stringify(body),
    });
    if (!answer.ok) throw new Error(`${path}: ${await answer.text()}`);
    return answer.json();
  };
  for (const [name, wanted, number] of [
    ["ana_lagos", "NG", 3],
    ["ravi_k", "IN", 5],
    ["claire75", "FR", 2],
  ]) {
    const country = countries.findIndex((one) => one.code === wanted);
    const { given, family, female, traits } = await ask(address, "invent", { country, number, female: null });
    const town = countries[country].towns[0];
    const character = { given, family, female, traits, birth: 4000, mortal: true, office: "head", town };
    const { token } = await guest("/join", "", { code, name, character });
    await guest("/do", token, { do: "say", text: "Fecho o acordo de remédios se a tarifa cair." });
    await guest("/do", token, { do: "propose", to: 0, treaty: 1, text: "Remédios por soja" });
  }
}

/** A public life that ended, with somebody to choose: `OFFICE=retired`. */
const RETIRED = "retired";

/** A game with a character from Campos dos Goytacazes, two years old, the same in every test: in office, and asking for votes again. */
async function play(address, wanted) {
  const start = Date.UTC(2028, 7, 1) / 864e5;
  if (wanted === FREE) {
    await ask(address, "create", { seed: "tests", start, player: null, forward: false, free: true });
    await advance(address, "month");
    const tools = [{ tool: "money", country: 30, millions: 5000 }];
    return void (await ask(address, "shape", { country: 30, tools }));
  }
  // Nobody plays, and the screens of a country show the first one: `OFFICE=observer`.
  if (wanted === "observer") {
    await ask(address, "create", {
      seed: "self check",
      start: Date.UTC(2026, 0, 1) / 864e5,
      player: null,
      forward: false,
    });
    return void (await advance(address, "year"));
  }
  const office = wanted === RETIRED || wanted === SHARED ? "head" : wanted;
  const { traits } = await ask(address, "invent", { country: 30, number: 3, female: true });
  const player = {
    given: "Marina",
    family: "Couto",
    female: true,
    birth: start - 15000,
    town: 9467,
    traits,
    mortal: true,
    office,
  };
  await ask(address, "create", { seed: "tests", start, player, forward: false });
  // A law in the first year has a result to show in the third, and one of today is still in the parliament.
  const { laws, kinds } = await ask(address, "rules", {});
  const numbered = (list, id) => list.find((one) => one.id === id).number;
  const propose = (values) =>
    office === "head" &&
    ask(address, "act", {
      do: "propose",
      law: numbered(laws, "minimum-wage"),
      kind: numbered(kinds, "ordinary"),
      values,
    });
  await propose([48_000]);
  for (let year = 0; year < 2; year += 1) {
    await advance(address, "year");
  }
  await propose([52_000]);
  // A company and a post abroad are lives of their own: `OFFICE=business` and `OFFICE=diplomat`.
  if (wanted === "business" || wanted === "diplomat") return;
  if (wanted === SHARED) return invite(address);
  if (wanted === RETIRED) return void (await ask(address, "liveOn", { life: "retire" }));
  await ask(address, "step", { do: "run", office });
  await ask(address, "step", { do: "press" });
  // A table with the closest of the largest countries, and something for the world to vote.
  if (office !== "head") return;
  const { leaders } = await ask(address, "relations", { country: 30 });
  const friend = leaders.toSorted((a, b) => b.trust - a.trust)[0].place.id;
  await ask(address, "deal", { world: "table", country: friend, kind: 5 });
  await ask(address, "deal", { world: "motion", bloc: 1, kind: 5, about: null });
  // A dispute that the player pressed until it became a war, to see one from close.
  const { list } = await ask(address, "conflicts", { country: 30, number: null });
  const mine = list.find((one) => !one.inside && one.sides.some((side) => side.id === 30));
  if (!mine) return;
  for (let time = 0; time < 4; time += 1)
    await ask(address, "deal", { world: "dispute", dispute: mine.number, how: 3 });
  await ask(address, "deal", { world: "war", dispute: mine.number });
}

export async function start({ game = false, office = process.env.OFFICE ?? "head" } = {}) {
  if (!existsSync(resolve(here, "../dist/index.html"))) throw new Error("Build the interface first: npm run build");
  const server = await serve();
  const { address } = server;
  if (game && program) await play(address, office);
  // The pipeline has Chrome. On a computer, the small Chromium of Playwright does the same with much less work;
  // `SUPERPOLITICAL_BROWSER` says where it is when it is not the version this Playwright asks for.
  const launched = chromium.launch({
    ...(process.env.CI ? { channel: "chrome" } : { executablePath: process.env.SUPERPOLITICAL_BROWSER }),
    args: ["--force-color-profile=srgb", "--font-render-hinting=none", "--enable-unsafe-swiftshader"],
  });
  const browser = await launched.catch((problem) => {
    server.stop();
    throw problem;
  });
  return {
    browser,
    address,
    async stop() {
      await browser.close();
      server.stop();
    },
  };
}

/** Opens a screen and waits until it is drawn, with its font and its pictures. */
export async function open(page, address, route) {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto(`${address}#${route}`);
  await page
    .waitForFunction((r) => document.documentElement.dataset.ready === r, route, { timeout: 15_000 })
    .catch(() => {
      throw new Error(`${route} did not open. ${errors[0] ?? "It gave no error."}`);
    });
  // The first drawing asks the engine for what goes in it. What is looked at is the screen with its answers.
  await page
    .waitForFunction(() => !document.querySelector("[data-waiting]"), undefined, { timeout: 30_000 })
    .catch(() => {
      throw new Error(`${route} never stopped loading. ${errors[0] ?? "It gave no error."}`);
    });
  await settle(page);
}

export async function settle(page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await Promise.all([...document.images].map((image) => image.decode().catch(() => {})));
    await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
  });
}

export const measure = (page) =>
  page.evaluate(`(() => { ${measureCode}; return [...measureFont(document), ...measure(document)]; })()`);

/** Runs jobs a few at a time and keeps the order of the answers. */
export async function together(jobs, width = Number(process.env.WORKERS ?? (process.env.CI ? 6 : 3))) {
  const answers = Array(jobs.length);
  let next = 0;
  await Promise.all(
    Array.from({ length: Math.min(width, jobs.length) }, async () => {
      while (next < jobs.length) {
        const i = next++;
        answers[i] = await jobs[i]();
      }
    }),
  );
  return answers;
}
