// Downloads the sources of the world into a folder, from the archive of this repository, and checks every one of them.
//
//   node tools/fetch-data.mjs [folder]
//
// What is already there and is right is not downloaded again. A file with another size or SHA-256 is refused.
import { createHash } from "node:crypto";
import { mkdir, readFile, rename, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";

const { version, archive, sources } = JSON.parse(await readFile(new URL("../data/sources.json", import.meta.url), "utf8"));
const folder = process.argv[2] ?? join(homedir(), ".cache", "superpolitical-data", version);
const files = sources.flatMap((source) => source.files);

const isRight = (bytes, file) => bytes.length === file.bytes && createHash("sha256").update(bytes).digest("hex") === file.sha256;

async function fetchOne(file) {
  const path = join(folder, file.file);
  const kept = await readFile(path).catch(() => null);
  if (kept && isRight(kept, file)) return "kept";
  const answer = await fetch(archive + file.file, { signal: AbortSignal.timeout(300_000) });
  if (!answer.ok) throw new Error(`${file.file}: the archive answered ${answer.status}`);
  const bytes = Buffer.from(await answer.arrayBuffer());
  if (!isRight(bytes, file)) throw new Error(`${file.file}: this is not the file in data/sources.json`);
  await writeFile(`${path}.part`, bytes);
  await rename(`${path}.part`, path);
  return "downloaded";
}

await mkdir(folder, { recursive: true });
const results = await Promise.allSettled(files.map(fetchOne));
const faults = results.filter((result) => result.status === "rejected");
for (const fault of faults) console.error(fault.reason.message);
if (faults.length > 0) process.exit(1);
console.log(`${files.length} files in ${folder}, ${results.filter((result) => result.value === "downloaded").length} downloaded.`);
