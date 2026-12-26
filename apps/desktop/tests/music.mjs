// Plays the real soundtrack in a real browser: every file is read, the loops have no seam, and the switch and the screens do what they say.
// Without the files (tools/fetch-music.mjs) there is nothing to check, and it says so.
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { open, start } from "./browser.mjs";

const folder = resolve(fileURLToPath(import.meta.url), "../../../../music");
const { tracks } = JSON.parse(readFileSync(resolve(folder, "music.json"), "utf8"));
if (!tracks.every((track) => existsSync(resolve(folder, track.file)))) {
  console.log("music: the files are not here, so there is nothing to check");
  process.exit(0);
}
let faults = 0;
const check = (fine, text) => {
  console.log(`${fine ? "ok  " : "FAIL"} ${text}`);
  if (!fine) faults += 1;
};
const { browser, address, stop } = await start({ game: true });
try {
  const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
  await context.addInitScript(() => localStorage.setItem("superpolitical.music", "served"));
  const asked = [];
  await context.route("**/music/*.mp3", (route) => {
    const file = new URL(route.request().url()).pathname.split("/").at(-1);
    asked.push(file.slice(0, 2));
    return route.fulfill({ body: readFileSync(resolve(folder, file)), contentType: "audio/mpeg" });
  });
  const page = await context.newPage();
  await open(page, address, "/");
  await page.mouse.click(5, 5);
  for (const track of tracks) {
    const told = await page.evaluate(async ({ file, seconds, lead, loop }) => {
      const bytes = await (await fetch(`music/${file}`)).arrayBuffer();
      const buffer = await new OfflineAudioContext(2, 1, 48_000).decodeAudioData(bytes);
      const sound = buffer.getChannelData(0);
      const [from, turn, size] = [Math.round(lead * 48_000), Math.round(seconds * 48_000), 9_600];
      let [apart, loud, last] = [0, 0, 0];
      for (let i = 0; i < size; i++) {
        const [one, other] = [sound[from + i], sound[from + turn + i] ?? 0];
        apart += (one - other) ** 2;
        loud += one ** 2;
        last = Math.max(last, Math.abs(sound[from + turn + i] - sound[from + turn + i - 1] || 0));
      }
      return { seconds: buffer.duration, seam: loop ? Math.sqrt(apart / Math.max(loud, 1e-9)) : 0, last };
    }, track);
    const long = told.seconds >= track.seconds + track.lead * 2 - 0.05;
    check(
      long && told.seam < 0.05,
      `${track.file}: ${told.seconds.toFixed(1)} s, seam ${(told.seam * 100).toFixed(2)}%`,
    );
  }
  asked.length = 0;
  for (const route of ["/world", "/economy", "/settings", "/crisis", "/count"]) {
    await open(page, address, route);
    await page.waitForTimeout(900);
  }
  // Each opening is a page of its own here, so the same track may be asked for again, but never one that the screen does not have.
  check(
    ["02", "07", "06"].every((name) => asked.includes(name)),
    `the screens ask for their tracks: ${asked.join(", ")}`,
  );
  await page.evaluate(() => localStorage.setItem("superpolitical.settings", JSON.stringify({ music: false })));
  await page.reload();
  asked.length = 0;
  await open(page, address, "/world");
  await page.mouse.click(5, 5);
  await page.waitForTimeout(900);
  check(asked.length === 0, "with the switch off, no file is loaded");
} finally {
  await stop();
}
console.log(`music: ${tracks.length} tracks, ${faults} faults`);
process.exit(faults ? 1 : 0);
