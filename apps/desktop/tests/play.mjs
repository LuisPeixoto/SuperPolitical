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
const NOTHING = {
  elections: false,
  leaders: false,
  deaths: false,
  crises: false,
  mine: false,
  scenes: false,
  country: null,
};
async function until(truth) {
  for (let time = 0; time < 200; time += 1) {
    if (await truth()) return;
    await new Promise((done) => setTimeout(done, 40));
  }
  throw new Error("what was expected never came");
}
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
  // Something else may be said at the same time, such as what was reached for the first time.
  const notice = page.locator(".toast", { hasText: "você tem" }).last();
  await notice.waitFor();
  await shot("said");
  must(await onTop(notice), "the notice must be above the dialog");
  const { capital } = await office();
  must((await notice.innerText()).includes(`você tem ${capital}`), `it must say how much there is: ${capital}`);
  await notice.getByRole("button").last().click();
  await notice.waitFor({ state: "detached" });
});

await story("a day is lived", async (page, shot) => {
  await ask(address, "clock", { stops: { ...NOTHING, scenes: true } });
  await open(page, address, "/today");
  const next = page.getByRole("button", { name: "Continuar" });
  for (let day = 0, lived = 0; lived < Number(process.env.SCENES ?? 3); day += 1) {
    must(day < 40, "forty days passed with nothing to live");
    const card = page.locator("section.now button[data-card]").first();
    const end = page.getByRole("button", { name: /Viver o próximo dia|Pular até algo acontecer/ });
    await card.or(end).first().waitFor();
    if (!(await card.count())) {
      await shot(`end-${day}`);
      const before = (await ask(address, "pulse")).day;
      await end.click();
      await until(async () => (await ask(address, "pulse")).day > before && !(await ask(address, "pulse")).advancing);
      continue;
    }
    await shot(`day-${day}`);
    const name = await card.getAttribute("data-card");
    await card.click();
    await page.locator(`main[data-scene="${name}"]`).waitFor();
    for (let step = 0; ; step += 1) {
      must(step < 60, `${name} never ends`);
      const scene = page.locator("main[data-scene]");
      if (!(await scene.count())) break;
      if (await scene.getAttribute("data-asking")) {
        await shot(`${name}-${step}`);
        await page.locator(".answers button").first().click();
      } else await next.click();
      await page.waitForTimeout(60);
    }
    lived += 1;
  }
  const told = await ask(address, "story");
  must(told.now === null, "nothing stays open");
});

await story("a vote is watched", async (page, shot) => {
  await ask(address, "clock", { stops: { ...NOTHING, scenes: false } });
  const { bills } = await ask(address, "government", { country: 30 });
  const bill = bills.find((one) => one.stage < 8 && one.needed > 0);
  must(bill, "there must be a bill in the parliament");
  await open(page, address, `/plenary/${bill.number}`);
  must((await page.locator("svg g.on").count()) > 100, "the votes must be lit");
  await shot("open");
  await page.getByRole("button", { name: /Fechar o painel|Avançar até a votação/ }).click();
  await page.getByText(/^(Aprovado|Rejeitado)$/).waitFor({ timeout: 60_000 });
  await shot("closed");
});

await story("people are met", async (page, shot) => {
  await ask(address, "clock", { stops: NOTHING });
  const fresh = async () => {
    await ask(address, "clock", { advance: "day" });
    await until(async () => !(await ask(address, "pulse")).advancing);
    while ((await ask(address, "story")).now) await ask(address, "tale", { tale: "answer", choice: 0 });
  };
  /** Reads what is said and gives the answer at this position, until the scene ends. */
  const live = async (scene, answer) => {
    await page.locator(`main[data-scene="${scene}"]`).waitFor();
    for (let step = 0; await page.locator("main[data-scene]").count(); step += 1) {
      must(step < 60, `${scene} never ends`);
      if (await page.locator("main[data-asking]").count()) {
        await shot(`${scene}-${step}`);
        const answers = page.locator(".answers button");
        await answers.nth(Math.min(answer, (await answers.count()) - 1)).click();
      } else await page.getByRole("button", { name: "Continuar" }).click();
      await page.waitForTimeout(60);
    }
  };
  await fresh();
  await open(page, address, "/people");
  await page.locator('[data-bond="aide"]').click();
  await page.getByRole("button", { name: "Conversar" }).click();
  await live("talk", 9);
  await fresh();
  await open(page, address, "/people");
  await page.locator('[data-bond="chief"]').click();
  await page.getByRole("button", { name: "Escrever uma carta" }).click();
  await live("write-letter", 1);
  // A plot needs somebody against and somebody with.
  await open(page, address, "/plots");
  await page.getByRole("button", { name: "Tramar contra alguém" }).click();
  const dialog = page.getByRole("dialog");
  await dialog.locator("[aria-pressed]").first().click();
  await shot("plot");
  await dialog.getByRole("button", { name: "Começar" }).click();
  await page.getByText("A sua trama").waitFor();
  must((await ask(address, "plots")).plot.partners.length === 1, "the plot must have who was chosen");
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

await story("a table is called and something of here is done", async (page, shot) => {
  for (let month = 0; month < 2; month++) {
    await ask(address, "clock", { advance: "month" });
    while ((await ask(address, "pulse")).advancing) await new Promise((done) => setTimeout(done, 50));
  }
  await open(page, address, "/ours");
  const act = page.locator("section section", { hasText: "Decretar ponto facultativo" });
  await act.getByRole("button").click();
  await act.getByText("Feito há pouco").waitFor();
  await shot("ours");
  await open(page, address, "/summit");
  await page
    .getByRole("button", { name: /^Chamar/ })
    .first()
    .click();
  await page.getByText("As cláusulas").first().waitFor();
  await page.getByRole("button", { name: "Pedir o fim desta" }).first().click();
  await page.getByText("2/7").waitFor();
  await shot("table");
});

// These begin other games, so they come after everything that needs the first one.
await story("a life begins", async (page, shot) => {
  await open(page, address, "/new");
  await page.getByRole("button", { name: "Viver esta vida" }).click();
  for (let question = 0; question < 5; question += 1) {
    await page
      .getByRole("radio")
      .nth(question % 4)
      .click();
    if (question === 1) await shot("question");
    await page.getByRole("button", { name: /^(Próxima|Começar)$/ }).click();
  }
  // The first thing in a new life is a knock on the gate, and not a form.
  const card = page.locator('button[data-card="first-night"]');
  await card.waitFor({ timeout: 60_000 });
  await shot("first-day");
  await card.click();
  await page.locator('main[data-scene="first-night"]').waitFor();
  await shot("first-scene");
  must((await ask(address, "office")) === null, "a teacher begins without an office");
  // The map of the second visit is the one of the first, so it is there at once.
  const map = page.locator("[data-map][data-ready]");
  await open(page, address, "/world");
  await map.waitFor({ timeout: 30_000 });
  await open(page, address, "/matters");
  await page.evaluate(() => (location.hash = "/world"));
  const before = Date.now();
  await map.waitFor();
  must(Date.now() - before < 700, `the map took ${Date.now() - before} ms to come back`);
});

await story("a life of another kind is lived", async (page, shot) => {
  await open(page, address, "/new");
  await page.getByRole("button", { name: /Vereadora em crise/ }).click();
  await page.getByText("Primeiro dia, já em crise").first().waitFor({ timeout: 60_000 });
  await shot("fire");
  await open(page, address, "/calling");
  await page
    .getByRole("button", { name: "Correr com a tropa", exact: false })
    .or(page.getByRole("button", { name: "Ouvir gente na porta" }))
    .click();
  await page.getByText(/de novo em 1 dia/).waitFor();
  await open(page, address, "/back");
  await page.getByText("Travou? Três passos").waitFor();
  await open(page, address, "/workshop");
  await page.getByText("Desafio da semana").waitFor();
  await shot("workshop");
});

await stop();
process.exit(faults ? 1 : 0);
