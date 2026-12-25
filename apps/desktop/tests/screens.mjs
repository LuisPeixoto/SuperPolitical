// The three checks that open the built interface in a browser, at the same time: layout, access and likeness to the reference.
import { spawn } from "node:child_process";
import { resolve } from "node:path";
import { here } from "./browser.mjs";

const run = (file) =>
  new Promise((done) => {
    const child = spawn(process.execPath, [resolve(here, file)], { stdio: ["ignore", "pipe", "pipe"] });
    let text = "";
    child.stdout.on("data", (part) => (text += part));
    child.stderr.on("data", (part) => (text += part));
    child.on("exit", (code) => done({ file, code, text }));
  });

const results = await Promise.all(["layout.mjs", "access.mjs", "compare.mjs"].map(run));
for (const { file, code, text } of results) console.log(`${code ? "FAIL" : "ok"} ${file}\n${text}`);
process.exit(results.some((result) => result.code) ? 1 : 0);
