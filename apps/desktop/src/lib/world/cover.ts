import { sceneColors } from "../tokens.ts";
import { face } from "../ui/face.ts";
import type { PersonCard } from "../engine/types.ts";

/** The front page of a newspaper about a life, as a picture that can be kept or shown to a friend. */
export interface Cover {
  who: PersonCard;
  paper: string;
  day: string;
  title: string;
  lines: readonly string[];
}
const [W, H] = [1200, 1600];
const safe = (text: string) => text.replace(/[&<>"]/g, (sign) => `&#${sign.charCodeAt(0)};`);

/** Cuts a sentence in lines that fit. A letter is about half as wide as it is high. */
function wrap(text: string, size: number, width: number): string[] {
  const most = Math.floor(width / (size * 0.52));
  return text.split(" ").reduce<string[]>((lines, word) => {
    const last = lines.at(-1);
    if (last !== undefined && last.length + word.length < most) lines[lines.length - 1] = `${last} ${word}`;
    else lines.push(word);
    return lines;
  }, []);
}

export function coverSvg({ who, paper, day, title, lines }: Cover): string {
  const [page, grey] = sceneColors.paper;
  const ink = sceneColors.floor[2];
  const font = `font-family="Schibsted Grotesk Variable, Arial, sans-serif" fill="${ink}"`;
  const head = wrap(title, 96, W - 140);
  const portrait = face({ looks: who.looks, female: who.female, age: who.age, seed: who.id }).replace(
    "<svg ",
    `<svg x="70" y="${300 + head.length * 104}" `,
  );
  const top = 300 + head.length * 104;
  let y = top + 40;
  const words = lines
    .flatMap((one) => [...wrap(one, 34, W - 640), ""])
    .slice(0, 22)
    .map((line) => `<text x="520" y="${(y += 44)}" font-size="34" ${font}>${safe(line)}</text>`)
    .join("");
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}"><rect width="${W}" height="${H}" fill="${page}"/><text x="${W / 2}" y="110" text-anchor="middle" font-size="72" font-weight="800" ${font}>${safe(paper)}</text><path d="M70 140H${W - 70}M70 190H${W - 70}" stroke="${ink}" stroke-width="4"/><text x="70" y="176" font-size="26" ${font}>${safe(day)}</text>${head.map((line, at) => `<text x="70" y="${290 + at * 104}" font-size="96" font-weight="800" letter-spacing="-3" ${font}>${safe(line)}</text>`).join("")}${portrait}<text x="70" y="${top + 530}" font-size="34" font-weight="700" ${font}>${safe(who.name)}</text>${words}<path d="M70 ${H - 90}H${W - 70}" stroke="${grey}" stroke-width="3"/><text x="70" y="${H - 48}" font-size="24" ${font}>Superpolitical</text></svg>`;
}

/** The same picture as a PNG file, saved where the system keeps what is downloaded. */
export async function savePng(svg: string, name: string): Promise<void> {
  const image = new Image();
  image.src = `data:image/svg+xml,${encodeURIComponent(svg)}`;
  await image.decode();
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [W, H];
  canvas.getContext("2d")!.drawImage(image, 0, 0);
  const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, "image/png"));
  if (!blob) return;
  const link = document.createElement("a");
  link.href = URL.createObjectURL(blob);
  link.download = `${name}.png`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}
