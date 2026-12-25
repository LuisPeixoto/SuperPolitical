// Checks the design reference: every colour of the screens is a token, every link and image exists, and text is readable.
import { readFileSync, readdirSync, existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8");
const errors = [];

const tokens = JSON.parse(read("design/tokens.json"));
const collect = (node) =>
  typeof node === "string" ? (node.match(/#[0-9a-f]{6}\b/gi) ?? []) : node && typeof node === "object" ? Object.values(node).flatMap(collect) : [];
const known = new Set(collect(tokens).map((color) => color.toUpperCase()));
const long = (hex) => (hex.length === 4 ? "#" + [...hex.slice(1)].map((c) => c + c).join("") : hex).toUpperCase();

const pages = ["screens", "boards"].flatMap((folder) =>
  readdirSync(join(root, "design", folder)).filter((name) => name.endsWith(".html")).map((name) => `design/${folder}/${name}`));
for (const page of pages) {
  const html = read(page);
  if (page.includes("/screens/")) {
    for (const [hex] of html.matchAll(/#(?:[0-9a-f]{6}|[0-9a-f]{3})\b/gi)) {
      if (!known.has(long(hex))) errors.push(`${page}: ${hex} is not in design/tokens.json`);
    }
  }
  for (const [, target] of html.matchAll(/(?:href|src)="([^"#]+)"/g)) {
    if (/^https?:/.test(target)) errors.push(`${page}: loads ${target} from the internet`);
    else if (!existsSync(join(root, dirname(page), target))) errors.push(`${page}: ${target} does not exist`);
  }
  if (!existsSync(join(root, page.replace(/html$/, "webp")))) errors.push(`${page}: has no image beside it`);
}

const luminance = (hex) => {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
export const contrast = (a, b) => {
  const [x, y] = [luminance(a), luminance(b)].sort((m, n) => n - m);
  return (x + 0.05) / (y + 0.05);
};
const color = (name) => tokens.color[name].value;
const need = (text, surface, minimum) => {
  const ratio = contrast(color(text), color(surface));
  if (ratio < minimum) errors.push(`contrast of ${text} on ${surface} is ${ratio.toFixed(2)}, below ${minimum}`);
};
for (const surface of ["bg", "panel", "raised"]) {
  for (const text of ["ink", "body", "muted", "you", "positive", "warning", "critical", "party-1", "party-2"]) need(text, surface, 4.5);
}
for (const fill of ["you", "ink", "positive", "warning", "critical", "party-1", "party-2"]) need("bg", fill, 4.5);
for (const surface of ["bg", "panel"]) need("line-strong", surface, 3);

if (errors.length) {
  console.error([...new Set(errors)].join("\n"));
  process.exit(1);
}
console.log(`design: ${pages.length} pages, ${known.size} colours, contrast and links are fine`);
