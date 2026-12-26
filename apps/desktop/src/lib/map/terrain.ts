import heights from "$design/map/heights.png";
import relief from "$design/map/relief.jpg";

/** The four ways to look at the map (MAP-06). */
export const views = ["political", "geographic", "topographic", "satellite"] as const;
export type ViewName = (typeof views)[number];

/** Where each colour of the height begins, in metres. */
export const bands = [0, 200, 500, 1000, 2000, 3500] as const;
export const bandTones = [1, 2, 3, 4, 5].map((at) => `scale-damage-${at}`).concat("ink");

/** The height, in metres, of a value of `heights.png` (scripts/heights.mjs). Zero is the sea, or land that nobody measured. */
export const metres = (value: number) => (value / 255) ** 2 * 6000;

/** The colour of a height, from red to blue. Between two bands it goes from one to the other in a short step, as a printed map does. */
export function tint(height: number, colors: readonly (readonly number[])[]): [number, number, number] {
  let at = 0;
  while (at < bands.length - 1 && height >= bands[at + 1]!) at += 1;
  const [from, to] = [colors[at]!, colors[Math.min(at + 1, colors.length - 1)]!];
  const next = bands[at + 1];
  const near = next === undefined ? 0 : Math.max(0, (height - bands[at]!) / (next - bands[at]!) - 0.75) * 2;
  const mix = (i: number) => from[i]! + (to[i]! - from[i]!) * near;
  return [mix(0), mix(1), mix(2)];
}

const picture = async (address: string) => {
  const image = new Image();
  image.src = new URL(address, location.href).href;
  await image.decode();
  return image;
};

const WIDTH = 1600;
let made: { colors: string; url: Promise<string> } | undefined;

/** The relief with the colours of the height, in the palette of the player. It is drawn once and kept. */
export function topographic(colors: readonly (readonly number[])[]): Promise<string> {
  const key = JSON.stringify(colors);
  if (made?.colors !== key) {
    void made?.url.then((url) => URL.revokeObjectURL(url));
    made = { colors: key, url: draw(colors) };
  }
  return made.url;
}

async function draw(colors: readonly (readonly number[])[]): Promise<string> {
  const [shade, height] = await Promise.all([picture(relief), picture(heights)]);
  const [width, tall] = [WIDTH, Math.round((WIDTH * shade.height) / shade.width)];
  const paper = () => {
    const canvas = document.createElement("canvas");
    [canvas.width, canvas.height] = [width, tall];
    return [canvas, canvas.getContext("2d", { willReadFrequently: true })!] as const;
  };
  const [canvas, context] = paper();
  const [, soft] = paper();
  const [, high] = paper();
  const read = (from: CanvasRenderingContext2D) => from.getImageData(0, 0, width, tall).data;
  context.drawImage(shade, 0, 0, width, tall);
  // The slopes are what is left of the relief without its large stains of colour.
  soft.drawImage(shade, 0, 0, width / 40, tall / 40);
  soft.drawImage(soft.canvas, 0, 0, width / 40, tall / 40, 0, 0, width, tall);
  high.drawImage(height, 0, 0, width, tall);
  const [sharp, blurred, ups] = [context.getImageData(0, 0, width, tall), read(soft), read(high)];
  const pixels = sharp.data;
  for (let i = 0; i < pixels.length; i += 4) {
    if (ups[i]! < 1) continue;
    const slope = Math.min(1.5, Math.max(0.45, (pixels[i + 1]! + 6) / (blurred[i + 1]! + 6)));
    const color = tint(metres(ups[i]!), colors);
    for (let part = 0; part < 3; part++) pixels[i + part] = color[part]! * slope * 0.74;
  }
  context.putImageData(sharp, 0, 0);
  const blob = await new Promise<Blob>((done, fail) =>
    canvas.toBlob((made) => (made ? done(made) : fail(new Error("The map could not be drawn."))), "image/jpeg", 0.9),
  );
  return URL.createObjectURL(blob);
}
