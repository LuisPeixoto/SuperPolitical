// Writes the tokens of design/tokens.json for the interface (CSS and TypeScript) and checks the colour of the native window.
// `--check` fails when a file is stale.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const check = process.argv.includes("--check");
const read = (path) => readFileSync(join(root, path), "utf8").replace(/\r\n/g, "\n");
const tokens = JSON.parse(read("design/tokens.json"));
const entries = (node) => Object.entries(node).filter(([name]) => name !== "$comment");
const errors = [];

const line = (name, value) => `  --${name}: ${value};`;
const css = [
  "/* Written by tools/tokens.mjs from design/tokens.json. Do not edit by hand. */",
  ":root {",
  "  color-scheme: dark;",
  ...entries(tokens.color).map(([name, { value }]) => line(name, value)),
  line("overlay", tokens.overlay.panel.value),
  ...entries(tokens.scale).flatMap(([name, steps]) => steps.map((value, i) => line(`scale-${name}-${i + 1}`, value))),
  line("font", `"${tokens.font.family} Variable", ${tokens.font.fallback.join(", ")}`),
  line("text-scale", 1),
  ...entries(tokens.text).map(([name, [size]]) => line(`size-${name}`, `calc(${size}px * var(--text-scale))`)),
  ...tokens.space.map((value) => line(`space-${value}`, `${value}px`)),
  ...entries(tokens.radius).map(([name, value]) => line(`radius-${name}`, `${value}px`)),
  ...entries(tokens.size).flatMap(([name, value]) =>
    Array.isArray(value) ? [line(name, value.map((v) => `${v}px`).join(" "))] : [line(name, `${value}px`)]),
  ...["fast", "base", "slow", "loop"].map((name) => line(`motion-${name}`, `${tokens.motion[name]}ms`)),
  line("easing", tokens.motion.easing),
  "}",
  ...entries(tokens.palettes).map(([palette, changes]) =>
    [`:root[data-palette="${palette}"] {`, ...entries(changes).map(([name, value]) => line(name, value)), "}"].join("\n")),
  ...entries(tokens.text).map(([name, [, height, spacing, weight]]) =>
    [`.t-${name} {`, `  font-size: var(--size-${name});`, `  line-height: ${height};`, `  letter-spacing: ${spacing};`, `  font-weight: ${weight};`, "}"].join("\n")),
  "",
].join("\n");

const names = entries(tokens.color).map(([name]) => name);
const ts = `// Written by tools/tokens.mjs from design/tokens.json. Do not edit by hand.
export type ColorName = ${names.map((name) => `"${name}"`).join(" | ")};
export type TextRole = ${entries(tokens.text).map(([name]) => `"${name}"`).join(" | ")};
export type ScaleName = ${entries(tokens.scale).map(([name]) => `"${name}"`).join(" | ")};
export type PaletteName = "standard" | ${entries(tokens.palettes).map(([name]) => `"${name}"`).join(" | ")};

export const colorNames: readonly ColorName[] = ${JSON.stringify(names)};
export const textRoles: readonly TextRole[] = ${JSON.stringify(entries(tokens.text).map(([name]) => name))};
export const scaleSteps: Readonly<Record<ScaleName, number>> = ${JSON.stringify(Object.fromEntries(entries(tokens.scale).map(([name, steps]) => [name, steps.length])))};
/** The four colours that stand for a palette in Settings: the player, good, attention and a rival. */
export const palettePreviews: Readonly<Record<PaletteName, readonly string[]>> = ${JSON.stringify(Object.fromEntries(
  [["standard", {}], ...entries(tokens.palettes)].map(([name, changes]) => [name, ["you", "positive", "warning", "party-1"].map((color) => changes[color] ?? tokens.color[color].value)])))};
/** Colours of people, used only by the portrait editor. */
export const portraitColors = ${JSON.stringify({ skin: tokens.art.skin, hair: tokens.art.hair, clothes: tokens.art.clothes })} as const;
/** Colours of the generator of faces. */
export const faceColors = ${JSON.stringify(Object.fromEntries(entries(tokens.art.portrait).map(([name, value]) => [name.replace(/-(\w)/g, (_, letter) => letter.toUpperCase()), value])))} as const;
/** Colours of a city seen from above. */
export const cityColors = ${JSON.stringify(tokens.art.city)} as const;
/** Colours of the places where a scene happens. */
export const sceneColors = ${JSON.stringify(Object.fromEntries(entries(tokens.art.scene)))} as const;
export const motion = ${JSON.stringify({ fast: tokens.motion.fast, base: tokens.motion.base, slow: tokens.motion.slow })} as const;
`;

for (const [path, text] of [["apps/desktop/src/lib/tokens.css", css], ["apps/desktop/src/lib/tokens.ts", ts]]) {
  let current = "";
  try { current = read(path); } catch { /* first run */ }
  if (current === text) continue;
  if (check) errors.push(`${path} is stale: run node tools/tokens.mjs`);
  else writeFileSync(join(root, path), text);
}
const window = JSON.parse(read("apps/desktop/src-tauri/tauri.conf.json")).app.windows[0];
if (window.backgroundColor !== tokens.color.bg.value) errors.push("tauri.conf.json: the window background is not the token bg");
const [width, height] = tokens.viewport.minimum;
if (window.minWidth !== width || window.minHeight !== height) errors.push("tauri.conf.json: the smallest window is not the token viewport.minimum");

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
console.log(`tokens: ${names.length} colours, ${entries(tokens.text).length} text roles, ${entries(tokens.palettes).length + 1} palettes`);
