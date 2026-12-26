// Brings the soundtrack into `music/`, from the archive of this repository, and checks every file.
//
//   node tools/fetch-music.mjs
//
// The game also works without it, in silence. What is already there and is right is not downloaded again.
import { createHash } from "node:crypto";
import { readFile, rename, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";

const folder = fileURLToPath(new URL("../music", import.meta.url));
const { archive, tracks } = JSON.parse(await readFile(join(folder, "music.json"), "utf8"));
const isRight = (bytes, track) =>
  bytes.length === track.bytes && createHash("sha256").update(bytes).digest("hex") === track.sha256;
let brought = 0;
for (const track of tracks) {
  const path = join(folder, track.file);
  const kept = await readFile(path).catch(() => null);
  if (kept && isRight(kept, track)) continue;
  const answer = await fetch(archive + track.file, { signal: AbortSignal.timeout(300_000) });
  if (!answer.ok) throw new Error(`${track.file}: the archive answered ${answer.status}`);
  const bytes = Buffer.from(await answer.arrayBuffer());
  if (!isRight(bytes, track)) throw new Error(`${track.file}: this is not the file in music/music.json`);
  await writeFile(`${path}.part`, bytes);
  await rename(`${path}.part`, path);
  brought += 1;
}
console.log(`${tracks.length} tracks in ${folder}, ${brought} downloaded.`);
