// What the browser tests share: the built interface served locally, and one Chrome to open it.
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";
import ts from "typescript";
import { preview } from "vite";

export const here = dirname(fileURLToPath(import.meta.url));
export const root = resolve(here, "../../..");

const load = (path) =>
  ts.transpileModule(readFileSync(resolve(here, "../src/lib", path), "utf8"), {
    compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2022 },
  }).outputText;
const data = (code) => `data:text/javascript;base64,${Buffer.from(code).toString("base64")}`;
const partsUrl = data(load("views/parts.ts"));
/** The same list of screens and sizes the app uses to check itself. */
export const { views } = await import(
  data(load("views/list.ts").replace(/from "\.\/parts\.ts"/, `from "${partsUrl}"`))
);
const measureCode = load("measure.ts").replace(/^export /gm, "");

export async function start() {
  if (!existsSync(resolve(here, "../dist/index.html"))) throw new Error("Build the interface first: npm run build");
  const server = await preview({
    root: resolve(here, ".."),
    logLevel: "error",
    preview: { port: 0, host: "127.0.0.1" },
  });
  const address = server.resolvedUrls.local[0];
  const browser = await chromium.launch({
    channel: "chrome",
    args: ["--force-color-profile=srgb", "--font-render-hinting=none"],
  });
  return {
    browser,
    address,
    async stop() {
      await browser.close();
      await new Promise((done) => server.httpServer.close(done));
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
export async function together(jobs, width = 6) {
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
