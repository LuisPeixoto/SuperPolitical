// Redraws the relief of the design in the projection of the map (Mercator). It runs only when `design/map/base-world.jpg` changes:
//   node scripts/relief.mjs
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const source = readFileSync(resolve(root, "design/map/base-world.jpg")).toString("base64");
const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage();
const picture = await page.evaluate(async (data) => {
  const image = new Image();
  image.src = `data:image/jpeg;base64,${data}`;
  await image.decode();
  // The drawing is in the Miller projection, from 169° W to 191° E and down from 83° N.
  const miller = (latitude) => 1.25 * Math.log(Math.tan(Math.PI / 4 + 0.4 * latitude));
  const mercator = (latitude) => Math.log(Math.tan(Math.PI / 4 + latitude / 2));
  const scale = image.width / (2 * Math.PI);
  const top = (83 * Math.PI) / 180;
  const bottom = (Math.atan(Math.exp((miller(top) - image.height / scale) / 1.25)) - Math.PI / 4) / 0.4;
  const canvas = document.createElement("canvas");
  canvas.width = image.width;
  canvas.height = Math.round((mercator(top) - mercator(bottom)) * scale);
  const context = canvas.getContext("2d");
  for (let y = 0; y < canvas.height; y++) {
    const latitude = 2 * Math.atan(Math.exp(mercator(top) - y / scale)) - Math.PI / 2;
    const from = (miller(top) - miller(latitude)) * scale;
    context.drawImage(image, 0, Math.min(from, image.height - 1), image.width, 1, 0, y, image.width, 1.2);
  }
  return {
    url: canvas.toDataURL("image/jpeg", 0.84),
    bottom: (bottom * 180) / Math.PI,
    size: [canvas.width, canvas.height],
  };
}, source);
await browser.close();
writeFileSync(resolve(root, "design/map/relief.jpg"), Buffer.from(picture.url.split(",")[1], "base64"));
console.log(`design/map/relief.jpg: ${picture.size.join(" × ")}, down to ${picture.bottom.toFixed(4)}°`);
