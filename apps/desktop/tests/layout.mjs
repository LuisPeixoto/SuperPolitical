// Every screen, at every size it must support, in each language, palette and text size: nothing cut, outside or scrolling by accident.
import { measure, open, start, together, views } from "./browser.mjs";

const { browser, address, stop } = await start({ game: true });
const cases = [
  { name: "standard", settings: {} },
  { name: "large text", settings: { textSize: 130 }, only: /^(?!\/gallery\/screens\/)/ },
  {
    name: "small text, English, high contrast",
    settings: { textSize: 90, language: "en", palette: "contrast" },
    only: /^(?!\/gallery\/screens\/)/,
  },
];
let [checked, faults] = [0, 0];
try {
  const jobs = cases.flatMap((one) =>
    views
      .filter((view) => !one.only || one.only.test(view.route))
      .flatMap((view) =>
        view.sizes.map((size) => async () => {
          const context = await browser.newContext({
            viewport: { width: size[0], height: size[1] },
            reducedMotion: "reduce",
          });
          await context.addInitScript(
            (text) => localStorage.setItem("superpolitical.settings", text),
            JSON.stringify(one.settings),
          );
          const page = await context.newPage();
          const errors = [];
          page.on("pageerror", (error) => errors.push({ kind: "error", where: view.route, detail: error.message }));
          page.on(
            "console",
            (message) =>
              message.type() === "error" &&
              // The engine says no to what only who plays can ask, and the screens of an observer know it.
              !(process.env.OFFICE === "observer" && message.text().includes("status of 400")) &&
              errors.push({ kind: "error", where: view.route, detail: message.text() }),
          );
          await open(page, address, view.route);
          const found = [...errors, ...(await measure(page))];
          await context.close();
          return { title: `${view.route} ${size.join(" × ")} (${one.name})`, found };
        }),
      ),
  );
  for (const { title, found } of await together(jobs)) {
    checked += 1;
    faults += found.length;
    if (found.length)
      console.log(
        `FAIL ${title}\n${found
          .slice(0, 6)
          .map((f) => `  ${f.kind}: ${f.where}: ${f.detail}`)
          .join("\n")}`,
      );
  }
} finally {
  await stop();
}
console.log(`layout: ${checked} screens, ${faults} faults`);
process.exit(faults ? 1 : 0);
