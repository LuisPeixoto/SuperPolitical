// Turns the tracks that `tools/soundtrack` rendered into what the game carries, and writes `music/music.json`. It needs ffmpeg.
//
//   node tools/encode-music.mjs <folder with the .wav files> [track]
//
// MP3 is the only format that the three webviews read without help. It adds a little silence at both ends, which would be heard in a loop. So a
// looping track gets a piece of its own end before it and a piece of its own beginning after it: wherever the player begins inside of that, the
// sound that comes after one turn is the same, to the sample.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const [, , from, only] = process.argv;
if (!from) throw new Error("Say where the rendered tracks are.");
const to = fileURLToPath(new URL("../music", import.meta.url));
const list = join(to, "music.json");
const LEAD = 1;
const names = [
  ["01-tema-principal", false],
  ["02-um-mundo-que-nao-espera", true],
  ["03-primeiro-mandato", false],
  ["04-gabinete", true],
  ["05-campanha", true],
  ["06-noite-de-apuracao", true],
  ["07-sala-de-crise", true],
  ["08-dossie", true],
  ["09-posse", false],
  ["10-queda-e-legado", false],
];
const known = existsSync(list) ? JSON.parse(readFileSync(list, "utf8")) : { tracks: [] };
const run = (program, args) => execFileSync(program, args, { stdio: ["ignore", "pipe", "ignore"], maxBuffer: 1 << 26 });
for (const [name, loop] of names) {
  if (only && !name.startsWith(only)) continue;
  const source = join(from, `${name}${loop ? ".loop" : ""}.wav`);
  const file = `${name}.mp3`;
  const seconds = Number(run("ffprobe", ["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", source]));
  const wrap = `[0:a]asplit=3[a][b][c];[a]atrim=start=${seconds - LEAD},asetpts=PTS-STARTPTS[end];[c]atrim=end=${LEAD}[start];[end][b][start]concat=n=3:v=0:a=1[out]`;
  run("ffmpeg", [
    ...["-y", "-v", "error", "-threads", "2", "-i", source],
    ...(loop ? ["-filter_complex", wrap, "-map", "[out]"] : []),
    ...["-map_metadata", "-1", "-c:a", "libmp3lame", "-b:a", "192k", join(to, file)],
  ]);
  const bytes = readFileSync(join(to, file));
  const track = {
    file,
    seconds: Math.round(seconds * 48_000) / 48_000,
    lead: loop ? LEAD : 0,
    loop,
    bytes: bytes.length,
    sha256: createHash("sha256").update(bytes).digest("hex"),
  };
  known.tracks = [...known.tracks.filter((one) => one.file !== file), track].sort((a, b) => a.file.localeCompare(b.file));
  console.log(`${file}: ${(bytes.length / 1e6).toFixed(1)} MB, ${seconds.toFixed(1)} s`);
}
known.$comment = "The original soundtrack, rendered by tools/soundtrack and encoded by tools/encode-music.mjs. The files are not in the repository: tools/fetch-music.mjs brings them.";
known.archive ??= "https://github.com/LuisPeixoto/SuperPolitical/releases/download/music-6/";
writeFileSync(list, `${JSON.stringify({ $comment: known.$comment, archive: known.archive, tracks: known.tracks }, null, 2)}\n`);
