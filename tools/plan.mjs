// Keeps the plan consistent: phases, requirements, screens and content lists live in JSON, and the tables in docs/ are written
// from them. `node tools/plan.mjs` writes the tables; `--check` fails when one is stale or something was left out.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const check = process.argv.includes("--check");
const read = (path) => readFileSync(join(root, path), "utf8").replace(/\r\n/g, "\n");
const json = (path) => JSON.parse(read(path));
const errors = [];

const phases = json("docs/plan/phases.json");
const requirements = json("docs/plan/requirements.json");
const lists = json("docs/plan/content-lists.json");
const screens = json("design/screens.json");

const pad = (number) => String(number).padStart(2, "0");
const file = (phase) => `${pad(phase.number)}-${phase.slug}.md`;
const phaseOf = new Map(requirements.map((r) => [r.id, r.phase]));
// These describe how the engine, the data or the program behave. They need a phase, not a screen.
const technical = (id) => /^(SIM|DAD|NF|ARQ)-/.test(id);

// Rules
const unique = (ids, what) => {
  const seen = new Set();
  for (const id of ids) seen.has(id) ? errors.push(`${what} ${id} appears twice`) : seen.add(id);
};
unique(requirements.map((r) => r.id), "requirement");
unique(screens.map((s) => s.id), "screen");
for (const r of requirements) if (!phases.some((p) => p.number === r.phase)) errors.push(`${r.id} is in phase ${r.phase}, which does not exist`);
for (const phase of phases) if (!existsSync(join(root, "docs/phases", file(phase)))) errors.push(`phase ${phase.number} has no page`);
for (const screen of screens) {
  for (const type of ["html", "webp"]) if (!existsSync(join(root, `design/screens/${screen.id}.${type}`))) errors.push(`screen ${screen.id} has no ${type}`);
  if (!screen.stages?.length) errors.push(`screen ${screen.id} is in no phase`);
  for (const id of screen.requirements) {
    if (!phaseOf.has(id)) errors.push(`screen ${screen.id} names ${id}, which does not exist`);
    else if (!technical(id) && !screen.stages.some((s) => s.phase === phaseOf.get(id))) {
      errors.push(`${id} is due in phase ${phaseOf.get(id)}, but ${screen.id} delivers nothing then`);
    }
  }
}
for (const r of requirements) if (!technical(r.id) && !screens.some((s) => s.requirements.includes(r.id))) errors.push(`${r.id} has no screen`);
for (const item of lists) for (const id of item.requirements) if (!phaseOf.has(id)) errors.push(`list "${item.list}" names ${id}, which does not exist`);
const listed = new Set(lists.flatMap((item) => item.requirements));

// Tables
const table = (head, rows) => [`| ${head.join(" | ")} |`, `|${head.map(() => "---").join("|")}|`, ...rows.map((row) => `| ${row.join(" | ")} |`)].join("\n");
const dueIn = (screen, phase) => {
  const first = screen.stages[0].phase;
  return screen.requirements.filter((id) => (technical(id) ? Math.max(phaseOf.get(id), first) : phaseOf.get(id)) === phase);
};

const phaseSection = (phase) => {
  const own = screens.filter((s) => s.stages.some((stage) => stage.phase === phase.number));
  const fresh = own.filter((s) => s.stages[0].phase === phase.number).length;
  const out = [];
  out.push("## Screens", "");
  if (own.length) {
    out.push(`${fresh} new, ${own.length - fresh} that grow. Each one follows its picture in \`design/screens/\`.`, "");
    out.push(table(["Screen", "", "Delivers in this phase", "Requirements"], own.map((s) => [
      `[${s.title}](../../design/screens/${s.id}.webp)`,
      s.stages[0].phase === phase.number ? "New" : "Grows",
      s.stages.find((stage) => stage.phase === phase.number).delivers,
      dueIn(s, phase.number).join(", ") || "n/a",
    ])));
  } else out.push("None. This phase has no interface of its own.");
  const due = requirements.filter((r) => r.phase === phase.number);
  out.push("", "## Requirements", "", table(["ID", "Requirement"], due.map((r) => [r.id, r.text])));
  const content = lists.filter((item) => item.requirements.some((id) => phaseOf.get(id) === phase.number));
  if (content.length) {
    out.push("", "## Content to cover", "", "The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.", "");
    out.push(table(["List", "Items", "For"], content.map((item) => [item.list, item.items, item.requirements.filter((id) => phaseOf.get(id) === phase.number).join(", ")])));
  }
  return out.join("\n");
};

const overview = table(["Phase", "Release", "New screens", "Screens that grow", "Requirements", "Progress"], phases.map((phase) => {
  const own = screens.filter((s) => s.stages.some((stage) => stage.phase === phase.number));
  const fresh = own.filter((s) => s.stages[0].phase === phase.number).length;
  return [`[${phase.number}. ${phase.title}](phases/${file(phase)})`, `v${phase.release}`, fresh, own.length - fresh, requirements.filter((r) => r.phase === phase.number).length, `[#${phase.issue}](https://github.com/LuisPeixoto/SuperPolitical/issues/${phase.issue})`];
}));

const areas = [["entry", "Entry and modes"], ["world", "World"], ["government", "Government"], ["politics", "Politics"], ["news", "News"], ["economy", "Economy"], ["business", "Business"], ["society", "Society"], ["diplomacy", "Diplomacy"], ["defense", "Defence"], ["character", "Character"], ["statistics", "Statistics"], ["settings", "Settings"]];
for (const screen of screens) if (!areas.some(([id]) => id === screen.area)) errors.push(`screen ${screen.id} is in an unknown area`);
const link = (number) => `[${number}](phases/${file(phases.find((p) => p.number === number))})`;
const screenIndex = areas.map(([id, title]) => [`## ${title}`, "", table(["Screen", "In the interface", "Phases", "Requirements"], screens.filter((s) => s.area === id).map((s) => [
  `[${s.title}](../design/screens/${s.id}.webp)`, s.titlePt, s.stages.map((stage) => link(stage.phase)).join(", "), s.requirements.join(", ") || "n/a",
]))].join("\n")).join("\n\n");

const groups = [["MUN", "World and time"], ["PER", "Characters and career"], ["ELE", "Parties, campaigns and elections"], ["GOV", "Government"], ["LEI", "Laws, justice and corruption"], ["ECO", "Economy and finance"], ["SOC", "Society and public services"], ["INF", "Infrastructure, energy and environment"], ["GEO", "Geopolitics"], ["DEF", "Defence and intelligence"], ["MID", "Media and influence"], ["MAP", "Map"], ["INT", "Interface"], ["REL", "Reports and forecasts"], ["IA", "Advisors and generated text"], ["MOD", "Modes and creation"], ["EXT", "Extra modules"], ["SIM", "Simulation model"], ["DAD", "Coverage and data"], ["NF", "Non-functional goals"], ["ARQ", "Architecture decisions"]];
const requirementTables = groups.map(([prefix, title]) => [`## ${title}`, "", table(["ID", "Requirement", "Phase", "Screens"], requirements.filter((r) => r.id.startsWith(prefix + "-")).map((r) => [
  r.id, r.text, link(r.phase), screens.filter((s) => s.requirements.includes(r.id)).map((s) => `[${s.title}](../design/screens/${s.id}.webp)`).join(", ") || "n/a",
]))].join("\n")).join("\n\n");

const sections = [...new Set(lists.map((item) => item.section))];
const listTables = sections.map((section) => [`## ${section}`, "", table(["List", "Items", "Requirements", "Phases"], lists.filter((item) => item.section === section).map((item) => [
  item.list, item.items, item.requirements.join(", "), [...new Set(item.requirements.map((id) => phaseOf.get(id)))].sort((a, b) => a - b).map(link).join(", "),
]))].join("\n")).join("\n\n");

const fill = (path, content) => {
  const before = read(path);
  const [start, end] = ["<!-- plan:start -->", "<!-- plan:end -->"];
  const [a, b] = [before.indexOf(start), before.indexOf(end)];
  if (a < 0 || b < a) return errors.push(`${path}: the plan markers are missing`);
  const after = `${before.slice(0, a + start.length)}\n${content}\n${before.slice(b)}`;
  if (after === before) return;
  if (check) errors.push(`${path} is stale: run node tools/plan.mjs`);
  else writeFileSync(join(root, path), after);
};
if (!errors.length) {
  for (const phase of phases) fill(`docs/phases/${file(phase)}`, phaseSection(phase));
  fill("docs/roadmap.md", overview);
  fill("docs/screens.md", screenIndex);
  fill("docs/requirements.md", requirementTables);
  fill("docs/content-lists.md", listTables);
}

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
const functional = requirements.filter((r) => !technical(r.id)).length;
console.log(`plan: ${phases.length} phases, ${screens.length} screens, ${requirements.length} requirements (${functional} functional), ${lists.length} content lists, ${listed.size} requirements with content`);
