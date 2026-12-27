// Plays: opens the screens, does what a player does with the mouse and checks what the game answers. Layout is measured elsewhere.
import { mkdirSync } from "node:fs";
import { ask, open, start } from "./browser.mjs";

const { browser, address, stop } = await start({ game: true });
const shots = process.env.SHOTS;
if (shots) mkdirSync(shots, { recursive: true });
const only = process.env.STORY?.split(",");
let faults = 0;

/** One thing a player tries. It fails with the first sentence that is not true. */
async function story(name, play) {
  if (only && !only.includes(name)) return;
  const context = await browser.newContext({ viewport: { width: 1920, height: 1080 }, reducedMotion: "reduce" });
  const page = await context.newPage();
  page.setDefaultTimeout(8_000);
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  const shot = (label) => shots && page.screenshot({ path: `${shots}/${name}-${label}.png` });
  try {
    await play(page, shot);
    if (errors.length) throw new Error(errors[0]);
    console.log(`ok   ${name}`);
  } catch (problem) {
    faults += 1;
    await shot("failed");
    console.log(`FAIL ${name}: ${problem.message.split("\n").slice(0, 4).join(" | ")}`);
  } finally {
    await context.close();
  }
}
function must(truth, sentence) {
  if (!truth) throw new Error(sentence);
}
/** Whether somebody can really see it and click it: the page itself says what is on top at its middle. */
const onTop = (target) =>
  target.evaluate((element) => {
    const { x, y, width, height } = element.getBoundingClientRect();
    const top = document.elementFromPoint(x + width / 2, y + height / 2);
    return !!top && (element.contains(top) || top.contains(element));
  });
const office = () => ask(address, "office");

await story("a work begins", async (page, shot) => {
  await open(page, address, "/works");
  const before = (await ask(address, "works", { country: 30 })).works.length;
  await page.getByRole("button", { name: "Nova obra" }).click();
  const dialog = page.getByRole("dialog");
  const begin = dialog.getByRole("button", { name: "Começar" });
  must(await begin.isDisabled(), "a work must not begin without a city");
  const cities = dialog.locator("ul button");
  await cities.first().waitFor();
  must((await cities.count()) >= 5, "the largest cities must be offered before anything is written");
  await dialog.getByRole("searchbox").or(dialog.getByRole("textbox")).first().fill("Crateús");
  const city = dialog.locator("ul button", { hasText: "Crateús" }).first();
  await city.waitFor();
  await city.scrollIntoViewIfNeeded();
  must(await onTop(city), "the city must be in sight inside the dialog");
  await city.click();
  await shot("chosen");
  await begin.click();
  await dialog.waitFor({ state: "hidden" });
  const after = (await ask(address, "works", { country: 30 })).works;
  must(after.length === before + 1, `there were ${before} works and now ${after.length}`);
  must(
    after.some((one) => one.town.name === "Crateús"),
    "the work must be in the chosen city",
  );
});

await story("a refusal is read", async (page, shot) => {
  // Strength ends after a few decisions; the next one is refused with the dialog still open.
  const { ministries } = await ask(address, "government", { country: 30 });
  for (let time = 0; (await office()).capital >= 8 && time < 30; time += 1)
    await ask(address, "act", { do: "mediate", body: ministries[time % ministries.length].body });
  await open(page, address, "/ministries/4");
  await page.getByRole("button", { name: "Criar", exact: true }).click();
  const dialog = page.getByRole("dialog");
  await dialog.locator("button", { hasText: "Criar" }).first().click();
  const notice = page.locator(".toast").last();
  await notice.waitFor();
  await shot("said");
  must(await onTop(notice), "the notice must be above the dialog");
  const { capital } = await office();
  must((await notice.innerText()).includes(`você tem ${capital}`), `it must say how much there is: ${capital}`);
  await notice.getByRole("button").last().click();
  await notice.waitFor({ state: "detached" });
});

await story("a tax changes", async (page, shot) => {
  await ask(address, "clock", { advance: "month" });
  while ((await ask(address, "pulse")).advancing) await new Promise((done) => setTimeout(done, 50));
  await open(page, address, "/budget");
  await page.getByRole("link", { name: "Impostos", exact: true }).click();
  const tax = page.locator("li", { hasText: "Imposto de renda" }).first();
  await tax.waitFor();
  await tax.getByRole("slider").first().fill("120000");
  const send = page.getByRole("button", { name: "Mandar para votação" });
  await send.waitFor();
  await shot("moved");
  await send.click();
  await tax.getByRole("link", { name: "Em votação" }).waitFor();
  const { bills } = await ask(address, "government", { country: 30 });
  must(
    bills.some((bill) => bill.law === 2),
    "the bill must be in the parliament",
  );
});

await stop();
process.exit(faults ? 1 : 0);
