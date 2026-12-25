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
const accents = ["you", "positive", "warning", "critical", "party-1", "party-2"];
// How the colours look to someone who does not tell red from green (Machado, Oliveira and Fernandes, 2009).
const blindness = {
  deuteranopia: [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.01182, 0.04294, 0.968881]],
  protanopia: [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
};
const linear = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
const lab = ([r, g, b]) => {
  const f = (t) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116);
  const [x, y, z] = [
    f(Math.max(0, 0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505),
    f(Math.max(0, 0.2126 * r + 0.7152 * g + 0.0722 * b)),
    f(Math.max(0, 0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089),
  ];
  return [116 * y - 16, 500 * (x - y), 200 * (y - z)];
};
const seen = (hex, matrix) => lab(matrix.map((row) => row.reduce((sum, weight, i) => sum + weight * linear(hex)[i], 0)));

for (const [palette, changes] of [["standard", {}], ...Object.entries(tokens.palettes).filter(([name]) => name !== "$comment")]) {
  const color = (name) => changes[name] ?? tokens.color[name].value;
  const text = palette === "contrast" ? 7 : 4.5;
  const need = (front, back, minimum) => {
    const ratio = contrast(color(front), color(back));
    if (ratio < minimum) errors.push(`${palette} palette: contrast of ${front} on ${back} is ${ratio.toFixed(2)}, below ${minimum}`);
  };
  for (const surface of ["bg", "panel", "raised"]) for (const front of ["ink", "body", "muted", ...accents]) need(front, surface, text);
  for (const fill of ["ink", ...accents]) need("bg", fill, 4.5);
  for (const surface of ["bg", "panel"]) need("line-strong", surface, 3);
  if (palette === "safe") {
    for (const [name, matrix] of Object.entries(blindness)) {
      for (const [i, a] of accents.slice(0, 5).entries()) for (const b of accents.slice(i + 1, 5)) {
        const distance = Math.hypot(...seen(color(a), matrix).map((v, k) => v - seen(color(b), matrix)[k]));
        if (distance < 20) errors.push(`safe palette: ${a} and ${b} look alike with ${name} (${distance.toFixed(1)}, below 20)`);
      }
    }
  }
}
if (errors.length) {
  console.error([...new Set(errors)].join("\n"));
  process.exit(1);
}
console.log(`design: ${pages.length} pages, ${known.size} colours, contrast and links are fine`);
