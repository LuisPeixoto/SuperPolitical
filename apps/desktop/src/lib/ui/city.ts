import { cityColors as colors } from "../tokens.ts";

/** A city seen from above: avenues, blocks, parks and a river. The same number always gives the same city, and more people give more blocks. */
export interface CitySpot {
  x: number;
  y: number;
}
const [W, H] = [1200, 1080];

function dice(seed: number) {
  let state = (seed * 1664525 + 1013904223) >>> 0;
  return (from: number, to: number) => {
    state = (state * 1664525 + 1013904223) >>> 0;
    return from + (state / 4294967296) * (to - from);
  };
}
const n = (value: number) => value.toFixed(1);

const drawn = new Map<string, { picture: string; spots: CitySpot[] }>();

export function cityPicture(seed: number, people: number): { picture: string; spots: CitySpot[] } {
  // Towns of the same size look alike in how full they are.
  const size = Math.max(0, Math.min(1, (Math.log10(Math.max(1_000, people)) - 3.6) / 2.6));
  const key = `${seed}:${Math.round(size * 20)}`;
  const known = drawn.get(key);
  if (known) return known;
  const roll = dice(seed + 11);
  const [cx, cy] = [W * roll(0.42, 0.58), H * roll(0.42, 0.58)];
  const reach = 260 + size * 620;
  const slope = roll(-0.16, 0.16);
  const river = { from: H * roll(0.2, 0.75), bend: roll(-190, 190), wide: roll(54, 92), dry: roll(0, 1) < 0.18 };
  const depth = (x: number) => river.from + river.bend * Math.sin((x / W) * Math.PI) + slope * (x - W / 2);
  let blocks = "";
  let homes = "";
  let parks = "";
  const step = 62;
  const spots: CitySpot[] = [];
  for (let gx = -2; gx < W / step + 2; gx++)
    for (let gy = -2; gy < H / step + 2; gy++) {
      const [x, y] = [gx * step + (gy % 2) * 9, gy * step + slope * gx * step];
      const far = Math.hypot((x - cx) * 0.9, y - cy) / reach;
      if (far > 1 + roll(-0.22, 0.14)) continue;
      if (!river.dry && Math.abs(y + 26 - depth(x + 26)) < river.wide / 2 + 34) continue;
      if (roll(0, 1) < 0.055) {
        parks += `<rect x="${n(x)}" y="${n(y)}" width="54" height="54" rx="7"/>`;
        spots.push({ x: x + 27, y: y + 27 });
        continue;
      }
      blocks += `<rect x="${n(x)}" y="${n(y)}" width="54" height="54" rx="5"/>`;
      for (let k = 0; k < 9; k++)
        if (roll(0, 1) < 0.92 - far * 0.5)
          homes += `<rect x="${n(x + 5 + (k % 3) * 16)}" y="${n(y + 5 + Math.floor(k / 3) * 16)}" width="${n(roll(8, 13))}" height="${n(roll(8, 13))}" fill-opacity="${n(roll(0.45, 1))}"/>`;
      if (roll(0, 1) < 0.04) spots.push({ x: x + 27, y: y + 27 });
    }
  const water = `M-20 ${n(depth(0))}${Array.from({ length: 13 }, (_, k) => `L${(k + 1) * 95} ${n(depth((k + 1) * 95))}`).join("")}`;
  const roads = [0.24, 0.5, 0.76]
    .map((at) => {
      const x = W * at + roll(-50, 50);
      return `M${n(x)} -20L${n(x + roll(-90, 90))} ${H + 20}M-20 ${n(H * at - (slope * W) / 2)}L${W + 20} ${n(H * at + (slope * W) / 2)}`;
    })
    .join("");
  const flows = river.dry
    ? ""
    : `<path d="${water}" stroke="${colors[0]}" stroke-width="${n(river.wide + 16)}"/><path d="${water}" stroke="${colors[9]}" stroke-width="${n(river.wide)}"/><path d="${water}" stroke="${colors[10]}" stroke-opacity=".5" stroke-width="3" stroke-dasharray="26 40"/>`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMid slice"><rect width="${W}" height="${H}" fill="${colors[0]}"/><g fill="${colors[1]}" fill-opacity=".38">${blocks}</g><g fill="${colors[1]}">${parks}</g><g fill="${colors[7]}">${homes}</g><g fill="none" stroke-linejoin="round">${flows}<path d="${roads}" stroke="${colors[3]}" stroke-width="9" stroke-opacity=".85"/></g></svg>`;
  const order = dice(seed + 5);
  const near = (one: CitySpot) => one.x > 120 && one.x < W - 120 && one.y > 200 && one.y < H - 160;
  const chosen = spots
    .filter(near)
    .map((spot) => ({ spot, at: order(0, 1) }))
    .sort((a, b) => a.at - b.at)
    .reduce<CitySpot[]>(
      (kept, { spot }) =>
        kept.some((one) => Math.hypot(one.x - spot.x, one.y - spot.y) < 210) ? kept : [...kept, spot],
      [],
    )
    .slice(0, 8)
    .map(({ x, y }) => ({ x: x / W, y: y / H }));
  const result = { picture: `data:image/svg+xml,${encodeURIComponent(svg)}`, spots: chosen };
  if (drawn.size > 12) drawn.clear();
  drawn.set(key, result);
  return result;
}
