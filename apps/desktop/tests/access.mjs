// The interface without a mouse and without eyes: rules of WCAG 2.2 AA in every screen, and the keyboard paths of the parts that need one.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { open, start, together, views } from "./browser.mjs";

const axe = readFileSync(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");
const { browser, address, stop } = await start({ game: true });
let failed = 0;
const fail = (text) => ((failed += 1), console.log(`FAIL ${text}`));

async function page(route, settings = {}) {
  const context = await browser.newContext({ viewport: { width: 1920, height: 1080 }, reducedMotion: "reduce" });
  await context.addInitScript(
    (text) => localStorage.setItem("superpolitical.settings", text),
    JSON.stringify(settings),
  );
  const one = await context.newPage();
  await open(one, address, route);
  return one;
}
const focused = (one) =>
  one.evaluate(() => {
    const e = document.activeElement;
    return e?.getAttribute("aria-label") ?? e?.textContent?.trim() ?? "";
  });

async function rules() {
  const jobs = ["standard", "safe", "contrast"].flatMap((palette) =>
    views.map((view) => async () => {
      const one = await page(view.route, { palette });
      await one.addScriptTag({ content: axe });
      const { violations } = await one.evaluate(() =>
        window.axe.run(document, {
          runOnly: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"],
        }),
      );
      await one.context().close();
      return violations.map(
        (v) =>
          `${view.route} (${palette}): ${v.id}, ${v.help}: ${v.nodes
            .slice(0, 3)
            .map((node) => `${node.target.join(" ")} ${node.any[0]?.message ?? ""}`)
            .join(" | ")}`,
      );
    }),
  );
  const found = (await together(jobs)).flat();
  found.forEach(fail);
  return jobs.length;
}

const paths = {
  async "a select opens, moves, searches by letter, chooses and closes"() {
    const one = await page("/settings");
    const select = one.getByRole("combobox");
    await select.focus();
    await one.keyboard.press("ArrowDown");
    if ((await one.getByRole("option").count()) !== 2) return "the list did not open";
    await one.keyboard.press("i");
    await one.keyboard.press("Enter");
    if ((await one.evaluate(() => document.documentElement.lang)) !== "en")
      return "the letter and Enter did not choose English";
    if (await one.getByRole("option").count()) return "the list stayed open";
    await one.keyboard.press("Enter");
    await one.keyboard.press("Escape");
    if (await one.getByRole("option").count()) return "Escape did not close the list";
    return (await one.evaluate(() => document.activeElement?.getAttribute("role"))) === "combobox"
      ? null
      : "the focus was lost";
  },
  async "a dialog keeps the focus inside, closes with Escape and gives the focus back"() {
    const one = await page("/gallery/surfaces");
    const button = one.getByRole("button", { name: "Abrir diálogo" });
    await button.focus();
    await one.keyboard.press("Enter");
    if (!(await one.getByRole("dialog").isVisible())) return "it did not open";
    for (let i = 0; i < 6; i += 1) {
      await one.keyboard.press("Tab");
      if (
        !(await one.evaluate(
          () => document.activeElement === document.body || !!document.activeElement?.closest("dialog"),
        ))
      )
        return "the focus left the dialog";
    }
    await one.keyboard.press("Escape");
    if (await one.getByRole("dialog").count()) return "Escape did not close it";
    return (await focused(one)).includes("Abrir diálogo") ? null : `the focus went to "${await focused(one)}"`;
  },
  async "a menu moves with the arrows, skips what is disabled and gives the focus back"() {
    const one = await page("/gallery/actions");
    await one.getByRole("button", { name: "Mais ações" }).focus();
    await one.keyboard.press("Enter");
    const seen = [];
    for (let i = 0; i < 4; i += 1) {
      seen.push(await focused(one));
      await one.keyboard.press("ArrowDown");
    }
    if (seen.join() !== "Ver dossiê,Comparar,Demitir,Ver dossiê") return `it went through ${seen.join(", ")}`;
    await one.keyboard.press("Escape");
    return (await focused(one)) === "Mais ações" ? null : "the focus was lost";
  },
  async "a slider, a switch and the palettes answer to the keyboard"() {
    const one = await page("/settings");
    await one.getByRole("slider").focus();
    await one.keyboard.press("ArrowRight");
    if (
      (await one.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--text-scale"))) !== "1.05"
    )
      return "the slider did not move one step";
    await one.getByRole("switch", { name: "Reduzir movimento" }).focus();
    await one.keyboard.press("Space");
    if ((await one.evaluate(() => document.documentElement.dataset.motion)) !== "reduced")
      return "the switch did not turn on";
    await one.getByRole("radio").first().focus();
    await one.keyboard.press("ArrowRight");
    if ((await one.evaluate(() => document.documentElement.dataset.palette)) !== "safe")
      return "the arrow did not change the palette";
    return (await one.getByRole("radio", { checked: true }).evaluate((e) => e === document.activeElement))
      ? null
      : "the focus did not follow the choice";
  },
  async "the first Tab offers to skip the navigation"() {
    const one = await page("/gallery/screens/laws");
    await one.keyboard.press("Tab");
    if ((await focused(one)) !== "Pular para o conteúdo") return `the first stop is "${await focused(one)}"`;
    await one.keyboard.press("Enter");
    return (await one.evaluate(() => document.activeElement?.tagName)) === "MAIN"
      ? null
      : "it did not go to the content";
  },
  async "a table sorts and says how, and draws only the rows in sight"() {
    const one = await page("/gallery/lists");
    const table = one.getByRole("table").first();
    if ((await table.locator("tbody tr").count()) > 40) return "it draws every row";
    await one.getByRole("button", { name: "Ordenar por Aprovação" }).press("Enter");
    if ((await table.getByRole("columnheader").nth(2).getAttribute("aria-sort")) !== "descending")
      return "the header does not say the order";
    const first = async () => (await table.locator("tbody tr td").nth(1).textContent())?.trim();
    if ((await first()) !== "79%") return `the first is ${await first()}`;
    await one
      .getByRole("region")
      .first()
      .evaluate((e) => (e.scrollTop = e.scrollHeight));
    await one.waitForFunction(() => document.querySelector("tbody tr:last-child th")?.textContent?.trim());
    return (await table.locator("tbody tr").last().getAttribute("aria-rowindex")) === "5571"
      ? null
      : "the last row was not reached";
  },
  async "every control shows where the focus is"() {
    const one = await page("/gallery/fields");
    for (let i = 0; i < 40; i += 1) {
      await one.keyboard.press("Tab");
      const bare = await one.evaluate(() => {
        const e = document.activeElement;
        if (!e || e === document.body) return null;
        const s = getComputedStyle(e);
        const around = getComputedStyle(e.closest("label") ?? e);
        return s.outlineStyle === "none" &&
          around.borderColor === getComputedStyle(document.documentElement).getPropertyValue("--line")
          ? e.outerHTML.slice(0, 90)
          : null;
      });
      if (bare) return bare;
    }
    return null;
  },
};

try {
  const checked = await rules();
  for (const [name, run] of Object.entries(paths)) {
    const problem = await run().catch((error) => error.message.split("\n")[0]);
    if (problem) fail(`${name}: ${problem}`);
    else console.log(`ok   ${name}`);
  }
  console.log(`access: ${checked} screens by the rules, ${Object.keys(paths).length} keyboard paths, ${failed} faults`);
} finally {
  await stop();
}
process.exit(failed ? 1 : 0);
