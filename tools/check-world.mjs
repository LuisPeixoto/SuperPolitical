// Lives thirty years of the whole world and compares the result with the one in the repository, so that every system gives the same world.
//
//   node tools/check-world.mjs            compares
//   node tools/check-world.mjs --write    accepts a new result, after a change that was meant to change the world
import { spawnSync } from "node:child_process";
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";

const expectedFile = new URL("../data/world-after-30-years.txt", import.meta.url);
const slowest = 100; // Milliseconds for one day (NF-01).

const program = ["run", "--quiet", "--release", "-p", "sp-cli", "--", "bench", "--years", "30"];
const { status, stdout } = spawnSync("cargo", program, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
if (status !== 0) process.exit(1);
console.log(stdout);
if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `\`\`\`\n${process.platform}-${process.arch}\n${stdout}\`\`\`\n`);

const result = /Fingerprint ([0-9a-f]{64})/.exec(stdout)?.[1];
const each = Number(/([\d.]+) ms each/.exec(stdout)?.[1]);
if (process.argv.includes("--write")) writeFileSync(expectedFile, `${result}\n`);
const expected = readFileSync(expectedFile, "utf8").trim();
if (!result || result !== expected) {
  console.error(`This world is not the one in the repository.\n  here:      ${result}\n  expected:  ${expected}`);
  process.exit(1);
}
if (!(each <= slowest)) {
  console.error(`A day took ${each} ms and the limit is ${slowest} ms.`);
  process.exit(1);
}
console.log("The same world as in the repository.");
