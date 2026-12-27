// Draws the height of the land from the heights of the inhabited places of GeoNames, in the projection of the relief. It runs only when the places
// or the relief change:
//   node scripts/heights.mjs ~/.cache/superpolitical-data/2026-12-25/geonames-cities500.zip
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const [, , zip] = process.argv;
if (!zip) throw new Error("Say where geonames-cities500.zip is.");
const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const places = execFileSync("unzip", ["-p", zip], { maxBuffer: 1 << 28 })
  .toString("utf8")
  .split("\n")
  .map((line) => line.split("\t"))
  .filter((fields) => fields.length > 16 && fields[16] !== "-9999" && fields[16] !== "")
  .map((fields) => [Number(fields[5]), Number(fields[4]), Math.max(0, Number(fields[16]))]);

// The same frame as the relief: from 169° W to 191° E and from 83° N to 59.8407° S (scripts/relief.mjs).
const [WIDTH, TOP, BOTTOM] = [1200, 83, -59.8407];
const mercator = (latitude) => Math.log(Math.tan(Math.PI / 4 + (latitude * Math.PI) / 360));
const HEIGHT = Math.round(((mercator(TOP) - mercator(BOTTOM)) * WIDTH) / (2 * Math.PI));
const grid = new Map();
for (const [longitude, latitude, height] of places) {
  const key = `${Math.floor(longitude)} ${Math.floor(latitude)}`;
  if (!grid.has(key)) grid.set(key, []);
  grid.get(key).push([longitude, latitude, height]);
}
/** The height of a point: the nearest places weigh the most. Far from any place, the search goes further. */
function heightAt(longitude, latitude) {
  const squeeze = Math.cos((latitude * Math.PI) / 180);
  let [sum, weight, found] = [0, 0, 0];
  // Further than this nobody lives, and a height from so far away would be invented: the ice of Greenland, for example.
  const furthest = Math.ceil(4 / Math.max(0.25, squeeze));
  for (let ring = 0; ring <= furthest && found < 10; ring++) {
    for (let y = -ring; y <= ring; y++)
      for (let x = -ring; x <= ring; x++) {
        if (Math.max(Math.abs(x), Math.abs(y)) !== ring) continue;
        const column = ((((Math.floor(longitude) + x + 180) % 360) + 360) % 360) - 180;
        for (const [east, north, height] of grid.get(`${column} ${Math.floor(latitude) + y}`) ?? []) {
          const away = ((((east - longitude + 540) % 360) + 360) % 360) - 180;
          const close = 1 / ((away * squeeze) ** 2 + (north - latitude) ** 2 + 0.02) ** 1.5;
          [sum, weight, found] = [sum + height * close, weight + close, found + 1];
        }
      }
  }
  return weight ? sum / weight : undefined;
}
const heights = new Uint8Array(WIDTH * HEIGHT);
for (let y = 0; y < HEIGHT; y++) {
  const turned = mercator(TOP) - ((y + 0.5) * 2 * Math.PI) / WIDTH;
  const latitude = (Math.atan(Math.exp(turned)) * 360) / Math.PI - 90;
  for (let x = 0; x < WIDTH; x++) {
    const longitude = ((((x + 0.5) * 360) / WIDTH - 169 + 180) % 360) - 180;
    // The low lands need more steps than the peaks: the value is the square root of the height, and 255 is 6,000 metres.
    const height = heightAt(longitude, latitude);
    if (height !== undefined)
      heights[y * WIDTH + x] = Math.max(1, Math.min(255, Math.round(Math.sqrt(height / 6000) * 255)));
  }
}
const browser = await chromium.launch({
  executablePath: process.env.SUPERPOLITICAL_BROWSER,
  channel: process.env.SUPERPOLITICAL_BROWSER ? undefined : "chrome",
});
const page = await browser.newPage();
const picture = await page.evaluate(
  async ([data, relief, width, height]) => {
    const image = new Image();
    image.src = `data:image/jpeg;base64,${relief}`;
    await image.decode();
    const canvas = document.createElement("canvas");
    [canvas.width, canvas.height] = [width, height];
    const context = canvas.getContext("2d", { willReadFrequently: true });
    context.drawImage(image, 0, 0, width, height);
    const pixels = context.getImageData(0, 0, width, height);
    const values = Uint8Array.from(atob(data), (letter) => letter.charCodeAt(0));
    for (let i = 0; i < values.length; i++) {
      const [r, g, b] = pixels.data.subarray(i * 4, i * 4 + 3);
      // The sea of the relief is blue and dark, and the ice is grey and light.
      const land = g > b + 3 || r > 74;
      const value = land ? values[i] : 0;
      pixels.data.set([value, value, value, 255], i * 4);
    }
    context.putImageData(pixels, 0, 0);
    return canvas.toDataURL("image/png");
  },
  [
    Buffer.from(heights).toString("base64"),
    readFileSync(resolve(root, "design/map/relief.jpg")).toString("base64"),
    WIDTH,
    HEIGHT,
  ],
);
await browser.close();
writeFileSync(resolve(root, "design/map/heights.png"), Buffer.from(picture.split(",")[1], "base64"));
console.log(`design/map/heights.png: ${WIDTH} × ${HEIGHT}, from ${places.length} places`);
