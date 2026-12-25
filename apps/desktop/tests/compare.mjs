// The six rebuilt screens beside the reference, drawn by the same browser at 1920 × 1080.
// It writes the pictures to tests/out and fails when a screen moves further from the reference than what was accepted.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import pixelmatch from "pixelmatch";
import { PNG } from "pngjs";
import { here, open, root, settle, start, together } from "./browser.mjs";

const accepted = JSON.parse(readFileSync(resolve(here, "accepted.json"), "utf8"));
const out = resolve(here, "out");
mkdirSync(out, { recursive: true });
const only = process.argv.slice(2);
const { browser, address, stop } = await start();
let failed = false;
try {
  const results = await together(
    Object.keys(accepted.screens)
      .filter((name) => !only.length || only.includes(name))
      .map((name) => async () => {
        const context = await browser.newContext({ viewport: { width: 1920, height: 1080 }, reducedMotion: "reduce" });
        const [ours, reference] = [await context.newPage(), await context.newPage()];
        await open(ours, address, `/gallery/screens/${name}`);
        await reference.goto(pathToFileURL(resolve(root, `design/screens/${name}.html`)).href);
        await settle(reference);
        const [a, b] = [PNG.sync.read(await ours.screenshot()), PNG.sync.read(await reference.screenshot())];
        const diff = new PNG({ width: a.width, height: a.height });
        const different = pixelmatch(a.data, b.data, diff.data, a.width, a.height, { threshold: 0.2 });
        for (const [kind, image] of [
          ["ours", a],
          ["reference", b],
          ["diff", diff],
        ])
          writeFileSync(resolve(out, `${name}-${kind}.png`), PNG.sync.write(image));
        await context.close();
        return { name, share: (100 * different) / (a.width * a.height) };
      }),
    3,
  );
  for (const { name, share } of results) {
    const limit = accepted.screens[name];
    if (share > limit) failed = true;
    console.log(
      `${share > limit ? "FAIL" : "ok  "} ${name}: ${share.toFixed(2)}% of the pixels differ (accepted: ${limit}%)`,
    );
  }
} finally {
  await stop();
}
process.exit(failed ? 1 : 0);
