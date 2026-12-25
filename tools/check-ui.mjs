// Rejects, in the interface's code, any visual value that is not a token and any sentence written outside the catalogues.
import { readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const source = join(root, "apps/desktop/src");
const generated = new Set(["lib/tokens.css", "lib/tokens.ts"]);
// The demo screens repeat the words of the reference, which are sample data and not text of the game.
const sample = /^lib\/demo\//;
const walk = (folder) => readdirSync(folder).flatMap((name) => {
  const path = join(folder, name);
  return statSync(path).isDirectory() ? walk(path) : [path];
});

const errors = [];
const lengths = /^(font-size|font|letter-spacing|border-radius|gap|row-gap|column-gap|padding|margin)(-|$)/;
const times = /^(transition|animation)/;
const checkStyle = (file, body, offset) => {
  for (const match of body.replace(/\/\*[\s\S]*?\*\//g, (text) => text.replace(/[^\n]/g, " ")).matchAll(/([\w-]+)\s*:\s*([^;{}]+)[;}]/g)) {
    const [, property, value] = match;
    const at = `${file}:${offset + body.slice(0, match.index).split("\n").length}`;
    const bare = value.replace(/var\([^)]*\)/g, "").replace(/calc\([^;]*\)/g, "");
    if (/#[0-9a-f]{3,8}\b|\b(rgb|hsl|oklch|lab)a?\(/i.test(bare)) errors.push(`${at}: colour "${value.trim()}" is not a token`);
    if (lengths.test(property) && /(?<![\w.])-?\d*\.?\d+(px|em|rem|pt)\b/.test(bare)) errors.push(`${at}: ${property}: ${value.trim()} is not a token`);
    if (times.test(property) && /\d(ms|s)\b/.test(bare)) errors.push(`${at}: ${property}: ${value.trim()} is not a token`);
    if (/^font-weight$/.test(property) && !["400", "600", "800", "inherit"].includes(value.trim())) errors.push(`${at}: font-weight ${value.trim()} does not exist`);
  }
};

let count = 0;
for (const path of walk(source)) {
  const file = relative(source, path).replaceAll("\\", "/");
  if (generated.has(file) || !/\.(svelte|css|ts)$/.test(file) || /\.test\.ts$/.test(file)) continue;
  count += 1;
  const text = readFileSync(path, "utf8").replace(/\r\n/g, "\n");
  const lineOf = (index) => text.slice(0, index).split("\n").length;
  // A font says there the weights it has, which is not a choice of style.
  if (file.endsWith(".css")) checkStyle(file, text.replace(/@font-face\s*\{[^}]*\}/g, (block) => block.replace(/[^\n]/g, " ")), 0);
  if (file.endsWith(".svelte")) {
    for (const match of text.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)) checkStyle(file, match[1], lineOf(match.index) - 1);
    const markup = text.replace(/<(script|style)[^>]*>[\s\S]*?<\/\1>|<!--[\s\S]*?-->/g, (part) => part.replace(/[^\n]/g, " "));
    for (const match of markup.matchAll(/style="([^"]*)"/g)) checkStyle(file, match[1].replace(/\{[^}]*\}/g, "var(--x)") + ";", lineOf(match.index) - 1);
    if (!sample.test(file)) {
      for (const match of markup.matchAll(/\s(aria-label|title|placeholder|alt)="([^"{]*\p{L}[^"{]*)"/gu)) errors.push(`${file}:${lineOf(match.index)}: "${match[2]}" belongs in the catalogue`);
      let depth = 0, tag = false, word = "", start = 0;
      for (let i = 0; i <= markup.length; i += 1) {
        const c = markup[i] ?? "<";
        if (depth === 0 && !tag && c !== "<" && c !== "{") { if (!word.trim()) start = i; word += c; continue; }
        if (c === "{") depth += 1;
        else if (c === "}") depth -= 1;
        else if (depth === 0 && c === "<") tag = true;
        else if (depth === 0 && c === ">" && markup[i - 1] !== "=") tag = false;
        if (/\p{L}{2,}/u.test(word)) errors.push(`${file}:${lineOf(start)}: "${word.trim()}" belongs in the catalogue`);
        word = "";
      }
    }
  }
  if (!sample.test(file) && /#[0-9a-f]{6}\b/i.test(text.replace(/<style[\s\S]*?<\/style>/g, "")) && !file.endsWith(".css")) errors.push(`${file}: a colour is written in the code`);
}
if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
console.log(`ui: ${count} files use only tokens and catalogues`);
