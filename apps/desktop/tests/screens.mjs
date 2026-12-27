// The three checks that open the built interface in a browser, at the same time: layout, access and likeness to the reference.
import { spawn } from "node:child_process";
import { resolve } from "node:path";
import { here } from "./browser.mjs";

/** A free world and a life that ended are other games, with one screen each. */
const others = process.env.SUPERPOLITICAL_SERVE
  ? [
      { OFFICE: "observer", ONLY: "/observer,/relations,/forces,/conflicts,/organizations/1,/fall" },
      { OFFICE: "free", ONLY: "/sandbox" },
      { OFFICE: "retired", ONLY: "/legacy" },
      { OFFICE: "business", ONLY: "/company,/market" },
      { OFFICE: "mayor", ONLY: "/council,/hall/9467,/me,/career" },
      { OFFICE: "diplomat", ONLY: "/career,/me" },
      { OFFICE: "shared", ONLY: "/shared,/world,/me" },
    ].map((env) => ["layout.mjs", env])
  : [];
const run = ([file, env]) =>
  new Promise((done) => {
    const child = spawn(process.execPath, [resolve(here, file)], {
      stdio: ["ignore", "pipe", "pipe"],
      env: { ...process.env, ...env },
    });
    let text = "";
    child.stdout.on("data", (part) => (text += part));
    child.stderr.on("data", (part) => (text += part));
    child.on("exit", (code) => done({ file: `${file} ${env.OFFICE ?? ""}`.trim(), code, text }));
  });

/** `PART=2/4` does a share of the large checks, and `PART=rest` does the small ones. Without it, everything. */
const { PART } = process.env;
const large = PART === "rest" ? [] : ["layout.mjs", "access.mjs"].map((file) => [file, {}]);
const small =
  PART && PART !== "rest"
    ? []
    : [["compare.mjs", { PART: "" }], ...others.map(([file, env]) => [file, { ...env, PART: "" }])];
const results = [];
// Two at a time: each one has its own browser and its own world.
const jobs = [...large, ...small];
await Promise.all(
  [0, 1].map(async () => {
    for (let job = jobs.shift(); job; job = jobs.shift()) results.push(await run(job));
  }),
);
for (const { file, code, text } of results) console.log(`${code ? "FAIL" : "ok"} ${file}\n${text}`);
process.exit(results.some((result) => result.code) ? 1 : 0);
