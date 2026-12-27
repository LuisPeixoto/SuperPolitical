import { faceColors as colors } from "../tokens.ts";

/** What makes a face, as the engine sends it: skin, hair, cut, width, eyes, eye colour, glasses, beard, earrings, clothes. */
export type Looks = readonly number[];
export interface Face {
  looks: Looks;
  female: boolean;
  age: number;
  /** Another number moves the strands, the background and the hour of the first grey hair. */
  seed: number;
  you?: boolean;
  /** What the face says now. Without it, the one of a picture. */
  mood?: Mood;
  /** Only the person, to stand in a place. */
  bare?: boolean;
  /** Clothes of every day, without a jacket. */
  plain?: boolean;
}
export type Mood = (typeof moods)[number];
export const moods = [
  "calm",
  "smile",
  "laugh",
  "angry",
  "hurt",
  "tired",
  "curious",
  "afraid",
  "cold",
  "false",
] as const;
/** How each part of the face moves: the corners of the mouth, how open the eyes are, the inner end and the arch of the brows, where the eyes look and how wide the mouth is. */
const moves: Record<
  Mood,
  readonly [mouth: number, open: number, inner: number, arch: number, x: number, y: number, wide: number]
> = {
  calm: [2.8, 1, 0, 0, 0, 0, 0],
  smile: [8.5, 0.9, -2, 2, 0, 0, 4],
  laugh: [9, 0.52, -2, 4, 0, 0, 6],
  angry: [-7, 0.92, 9, -7, 0, 0, -1],
  hurt: [-5, 0.85, -8, -2, 0, 3, 0],
  tired: [-1, 0.58, -4, 0, 0, 2, 0],
  curious: [0.5, 1.24, -4, 6, 3, 0, -1],
  afraid: [-4, 1.26, -8, 5, -3, 0, -3],
  cold: [-3, 0.72, 5, -4, 0, 0, 0],
  false: [6.5, 0.7, 2, 0, -5, 0, 4],
};

const cuts = {
  female: ["long", "wavy", "bob", "short", "curls", "afro", "bun", "scarf"],
  male: ["short", "quiff", "crew", "receding", "bald", "curly"],
} as const;
type Cut = (typeof cuts)["female" | "male"][number];
export const cutsOf = (female: boolean): readonly Cut[] => (female ? cuts.female : cuts.male);
const beards = [undefined, "light", "full", "goatee"] as const;

/** Small and always the same for the same seed. It only moves strands of hair, so it does not have to be the one of the engine. */
function dice(seed: number) {
  let state = (seed * 2654435761) >>> 0;
  return (from: number, to: number) => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return from + (((t ^ (t >>> 14)) >>> 0) / 4294967296) * (to - from);
  };
}

const n = (value: number) => String(Math.round(value));
const d = (value: number) => value.toFixed(1);
const sides = [-1, 1] as const;

const behind: Partial<Record<Cut, string>> = {
  long: "M200 66C108 62 96 150 100 230C102 300 92 352 104 404L296 404C308 352 298 300 300 230C304 150 292 62 200 66Z",
  wavy: "M200 62C104 58 92 140 92 214C80 262 98 290 88 336C96 372 124 372 140 360L262 360C280 374 306 368 312 334C302 292 320 262 308 214C308 140 296 58 200 62Z",
  bob: "M200 64C108 60 98 140 100 214C98 262 100 290 112 306L288 306C300 290 302 262 300 214C302 140 292 60 200 64Z",
  afro: "M200 34C92 30 62 118 74 196C78 252 112 280 134 274L266 274C290 280 322 252 326 196C338 118 308 30 200 34Z",
  curls: "M200 50C104 46 84 130 90 204C92 252 104 286 126 296L274 296C296 286 308 252 310 204C316 130 296 46 200 50Z",
};

/** The face of a person as a picture of 400 × 480, drawn from nothing but numbers. `detail` is how many of the strands are drawn. */
export function face(
  { looks, female, age, seed, you = false, mood, bare = false, plain = false }: Face,
  detail = 1,
): string {
  const [
    skin = 0,
    hairAt = 0,
    cutAt = 0,
    wide = 50,
    apart = 50,
    eyeAt = 0,
    glasses = 0,
    beardAt = 0,
    earrings = 0,
    dress = 0,
  ] = looks;
  const [bend, open, inside, arch, lookX, lookY, stretch] = moves[mood ?? "calm"];
  const roll = dice(seed + 1);
  const pick = <T>(options: readonly T[]) => options[Math.floor(roll(0, options.length)) % options.length]!;
  const [back, lips, shirt, tie, grey, white] = [
    pick(colors.backs),
    pick(colors.lips),
    pick(colors.shirts),
    pick(colors.ties),
    roll(46, 62),
    roll(63, 76),
  ];
  const cut = cutsOf(female)[cutAt % cutsOf(female).length]!;
  const [base, shade, light] = colors.skin[skin] ?? colors.skin[0];
  const [hair, shine] = colors.hair[age >= white ? 6 : age >= grey ? 5 : hairAt] ?? colors.hair[0];
  const beard = female || age < 20 ? undefined : beards[beardAt];
  const cloth = colors.clothes[dress] ?? colors.clothes[0];
  const narrow = skin === 6;

  // A child has a shorter face, rounder cheeks and larger eyes.
  const small = age < 15;
  const w = (female || small ? 69 : 75) + wide / 10 + (small ? 5 : 0);
  const jaw = (small ? 0.84 : female ? 0.62 : 0.8) + wide / 1200;
  const [chinWidth, chin] = small ? [24, 308] : female ? [20, 318] : [32, 326];
  const eye = 208;
  const spread = 32.5 + apart / 20;
  const old = Math.max(0, Math.min(1, (age - 38) / 32));
  const [left, right] = [200 - w, 200 + w];
  const neck = small ? 27 : female ? 33 : 46;
  const parts: string[] = [];
  const add = (text: string) => parts.push(text);
  const blur = (size: number) => `filter="url(#b${size})"`;
  const strands = (
    shape: string,
    count: number,
    one: (k: number, count: number) => string,
    opacity: number,
    width: number,
  ) => {
    const id = `s${parts.length}`;
    const total = Math.max(12, Math.round(count * detail));
    let lines = "";
    for (let k = 0; k < total; k++) lines += `<path d="${one(k, total)}" stroke="${pick([shine, shine, "#000"])}"/>`;
    add(
      `<clipPath id="${id}"><path d="${shape}"/></clipPath><g clip-path="url(#${id})" fill="none" stroke-width="${width}" stroke-opacity="${opacity}">${lines}</g>`,
    );
  };

  const head = `M200 86C${n(200 - w * 0.98)} 86 ${n(200 - w * 1.1)} 148 ${d(left)} 208C${n(200 - w * 0.97)} 250 ${n(200 - w * jaw)} 286 ${200 - chinWidth} ${chin - 8}Q200 ${chin + 8} ${200 + chinWidth} ${chin - 8}C${n(200 + w * jaw)} 286 ${n(200 + w * 0.97)} 250 ${d(right)} 208C${n(200 + w * 1.1)} 148 ${n(200 + w * 0.98)} 86 200 86Z`;
  const blurs = [1, 2, 3, 4, 5, 6, 8, 10, 14]
    .map(
      (size) =>
        `<filter id="b${size}" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="${size}"/></filter>`,
    )
    .join("");
  add(
    `<svg xmlns="http://www.w3.org/2000/svg" width="400" height="480" viewBox="0 0 400 480"><defs>${blurs}<clipPath id="c"><path d="${head}"/></clipPath><radialGradient id="b" cx=".35" cy=".25" r=".95"><stop offset="0" stop-color="${you ? colors.you : back}"/><stop offset="1" stop-color="${colors.edge}"/></radialGradient><linearGradient id="k" x1="0" x2="1" y1=".1" y2=".5"><stop offset="0" stop-color="${light}"/><stop offset=".42" stop-color="${base}"/><stop offset="1" stop-color="${shade}"/></linearGradient><linearGradient id="h" x1="0" x2="1" y1="0" y2=".6"><stop offset="0" stop-color="${shine}"/><stop offset=".55" stop-color="${hair}"/><stop offset="1" stop-color="${hair}"/></linearGradient></defs>${bare ? "" : `<rect width="400" height="480" fill="url(#b)"/>`}`,
  );

  // Hair behind the head.
  const rear = behind[cut];
  if (rear) {
    add(`<path d="${rear}" fill="url(#h)"/>`);
    if (cut === "afro" || cut === "curls") {
      const [rx, ry, cy] = cut === "afro" ? [124, 122, 158] : [106, 112, 160];
      for (let k = 0; k < 64; k++) {
        const a = ((150 + (240 * k) / 63) * Math.PI) / 180;
        add(
          `<circle cx="${n(200 + rx * Math.cos(a))}" cy="${n(cy + ry * Math.sin(a))}" r="${n(roll(9, 16))}" fill="${Math.cos(a) > -0.2 ? hair : shine}" opacity=".9"/>`,
        );
      }
      const curl = () => {
        const [x, y] = [roll(-128, 128), roll(34, 300)];
        return `M${n(200 + x)} ${n(y)}q${n(roll(-7, 7))} ${n(roll(-9, 9))} ${n(roll(-9, 9))} ${n(roll(2, 12))}`;
      };
      strands(rear, 900, curl, 0.45, 2);
    } else {
      const lock = (k: number, count: number) => {
        const x = ((k - count / 2) * 70) / count;
        return `M${n(200 + x * 1.2)} 60C${n(200 + x * 4.4 + roll(-8, 8))} ${n(150 + roll(-20, 20))} ${n(200 + x * 3.4 + roll(-16, 16))} 260 ${n(200 + x * 3.3 + roll(-10, 10))} 410`;
      };
      strands(rear, 70, lock, 0.35, 1.3);
    }
  }
  if (cut === "scarf")
    add(
      `<path d="M200 52C94 50 78 150 84 236C72 330 60 400 40 480H360C340 400 328 330 316 236C322 150 306 50 200 52Z" fill="${cloth}"/><path d="M200 52C94 50 78 150 84 236C72 330 60 400 40 480H130C120 380 108 300 112 210C116 130 150 84 200 80Z" fill="#fff" opacity=".10"/>`,
    );

  // Neck and clothes.
  add(
    `<path d="M${200 - neck} 292C${200 - neck} 340 ${194 - neck} 356 ${174 - neck} 372L${226 + neck} 372C${206 + neck} 356 ${200 + neck} 340 ${200 + neck} 292Z" fill="${base}"/><path d="M${200 - neck} 300Q200 ${chin + 40} ${200 + neck} 300L${202 + neck} 352Q200 ${chin + 46} ${204 - neck} 336Z" fill="${shade}" opacity=".85" ${blur(6)}/>`,
  );
  const casual = plain || small;
  if (cut !== "scarf") {
    const body = small ? 124 : female ? 158 : 184;
    add(
      `<path d="M${200 - body} 480C${200 - body} 400 ${n(200 - body * 0.66)} 384 ${186 - neck} 356L${216 + neck} 356C${n(200 + body * 0.66)} 384 ${200 + body} 400 ${200 + body} 480Z" fill="${cloth}"/>`,
    );
    if (casual)
      add(
        `<path d="M${190 - neck} 352Q200 414 ${210 + neck} 352L${200 + neck} 340H${200 - neck}Z" fill="${base}"/><path d="M${186 - neck} 358Q200 424 ${214 + neck} 358" stroke="${shirt}" stroke-opacity=".55" stroke-width="7" fill="none"/><path d="M262 396C330 404 350 440 352 480H250Z" fill="#000" opacity=".2" ${blur(10)}/>`,
      );
    else if (female)
      add(
        `<path d="M${186 - neck} 366L200 470L${214 + neck} 366C${200 + neck} 384 ${200 - neck} 384 ${186 - neck} 366Z" fill="${shirt}"/><path d="M${190 - neck} 364Q200 414 ${210 + neck} 364L${198 + neck} 346H${202 - neck}Z" fill="${base}" ${blur(3)}/><path d="M${190 - neck} 364Q200 414 ${210 + neck} 364" stroke="${shade}" stroke-width="3" fill="none" opacity=".5" ${blur(2)}/>`,
      );
    else {
      const collar = `M${206 + neck} 356L200 398L234 420L${224 + neck} 372Z`;
      add(
        `<path d="M${186 - neck} 352L200 404L${214 + neck} 352Z" fill="${base}"/><path d="M${196 - neck} 350Q200 392 ${204 + neck} 350L200 404Z" fill="${shade}" opacity=".6"/><path d="M${188 - neck} 364L200 480L${212 + neck} 364L200 392Z" fill="${shirt}"/><path d="M${194 - neck} 356L200 398L166 420L${176 - neck} 372Z" fill="${shirt}"/><path d="${collar}" fill="${shirt}"/><path d="${collar}" fill="#000" opacity=".12"/><path d="M188 398H212L217 414L206 422L216 480H184L194 422L183 414Z" fill="${tie}"/><path d="M200 398H212L217 414L206 422L216 480H200Z" fill="#000" opacity=".2"/>`,
      );
    }
    const lapel = neck + 18;
    if (!casual)
      add(
        `<path d="M${200 - lapel} 366L136 404L150 414L134 424L198 480H${230 - body}C110 420 ${180 - lapel} 380 ${200 - lapel} 366Z" fill="#fff" opacity=".07"/><path d="M${200 - lapel} 366L134 404L148 414L132 424L198 480M${200 + lapel} 366L266 404L252 414L268 424L202 480" stroke="#000" stroke-opacity=".5" stroke-width="2" fill="none"/><path d="M260 390C330 400 350 440 352 480H250Z" fill="#000" opacity=".22" ${blur(10)}/>`,
      );
  }

  if (!["scarf", "long", "wavy", "bob"].includes(cut))
    for (const q of sides)
      add(
        `<path d="M${d(200 + q * (w - 3))} 200C${d(200 + q * (w + 17))} 184 ${d(200 + q * (w + 20))} 214 ${d(200 + q * (w + 11))} 238C${d(200 + q * (w + 7))} 250 ${d(200 + q * (w - 2))} 250 ${d(200 + q * (w - 4))} 240Z" fill="${q < 0 ? base : shade}"/><path d="M${d(200 + q * (w + 3))} 206C${d(200 + q * (w + 12))} 200 ${d(200 + q * (w + 11))} 220 ${d(200 + q * (w + 5))} 232" stroke="${shade}" stroke-width="3" fill="none" opacity=".7"/>`,
      );

  // The face, with light from the left.
  add(`<path d="${head}" fill="url(#k)"/><g clip-path="url(#c)">`);
  add(
    `<ellipse cx="${d(right + 6)}" cy="230" rx="38" ry="110" fill="${shade}" opacity=".75" ${blur(14)}/><ellipse cx="${d(left - 4)}" cy="262" rx="16" ry="60" fill="${shade}" opacity=".45" ${blur(10)}/><ellipse cx="170" cy="136" rx="46" ry="28" fill="${light}" opacity=".55" ${blur(14)}/><ellipse cx="${n(200 - w * 0.56)}" cy="244" rx="22" ry="13" fill="${light}" opacity=".5" ${blur(8)}/>`,
  );
  add(
    `<path d="M${d(left)} 262Q${n(200 - w * 0.62)} 262 ${n(200 - w * 0.42)} 300L${d(left)} 310Z" fill="${shade}" opacity="${(0.28 + 0.25 * old).toFixed(2)}" ${blur(8)}/><path d="M${d(right)} 258Q${n(200 + w * 0.6)} 262 ${n(200 + w * 0.4)} 304L${d(right)} 310Z" fill="${shade}" opacity=".5" ${blur(8)}/>`,
  );
  if (female)
    add(
      `<ellipse cx="${n(200 - w * 0.55)}" cy="256" rx="20" ry="12" fill="${colors.blush[0]}" opacity=".20" ${blur(8)}/><ellipse cx="${n(200 + w * 0.55)}" cy="256" rx="18" ry="12" fill="${colors.blush[1]}" opacity=".18" ${blur(8)}/>`,
    );
  for (const q of sides)
    add(
      `<ellipse cx="${d(200 + q * spread)}" cy="${eye - 7}" rx="25" ry="14" fill="${shade}" opacity="${q < 0 ? 0.55 : 0.7}" ${blur(6)}/>`,
    );
  if (beard === "light" || beard === "full") {
    add(
      `<path d="M${d(left)} 222C${d(left + 8)} 250 ${n(200 - w * 0.6)} 262 166 262C186 254 214 254 234 262C${n(200 + w * 0.6)} 262 ${d(right - 8)} 250 ${d(right)} 222L${d(right + 4)} 340H${d(left - 4)}ZM176 274C186 268 214 268 224 274C226 288 214 296 200 296C186 296 174 288 176 274Z" fill="${hair}" fill-rule="evenodd" opacity="${beard === "full" ? 0.95 : 0.34}" ${blur(3)}/>`,
    );
    for (let k = 0; beard === "full" && k < 170 * detail; k++) {
      const [x, y] = [roll(-w, w), roll(262, chin + 4)];
      if (Math.abs(x) < 27 && y < 298) continue;
      add(
        `<path d="M${n(200 + x)} ${n(y)}q${n(roll(-3, 3))} 5 ${n(x * 0.05)} 11" stroke="${pick([shine, "#000"])}" stroke-opacity=".4" stroke-width="1.4" fill="none"/>`,
      );
    }
  }
  add("</g>");

  const nose = (female ? 15 : 19) + (skin === 4 || skin === 5 ? 3 : 0);
  add(
    `<path d="M196 ${eye - 6}C194 232 ${204 - nose} 240 ${200 - nose} 252" stroke="${shade}" stroke-width="4" fill="none" opacity=".35" ${blur(2)}/><path d="M206 ${eye - 8}C212 228 ${200 + nose} 240 ${201 + nose} 253C${196 + nose} 262 210 258 202 260L203 214Z" fill="${shade}" opacity=".62" ${blur(4)}/><path d="M198 ${eye - 2}L199 246" stroke="${light}" stroke-width="7" stroke-linecap="round" opacity=".6" ${blur(3)}/><ellipse cx="198" cy="248" rx="8" ry="6" fill="${light}" opacity=".6" ${blur(3)}/><path d="M${200 - nose} 254C${197 - nose} 246 ${203 - nose} 242 ${205 - nose} 245M${200 + nose} 254C${203 + nose} 246 ${197 + nose} 242 ${195 + nose} 245" stroke="${shade}" stroke-width="2.2" fill="none" opacity=".8"/><path d="M${203 - nose} 256Q${208 - nose} 252 194 258Q200 262 206 258Q${192 + nose} 252 ${197 + nose} 256" stroke="${colors.dark[0]}" stroke-opacity=".62" stroke-width="2.6" fill="none" stroke-linecap="round"/><ellipse cx="203" cy="265" rx="16" ry="5" fill="${shade}" opacity=".5" ${blur(3)}/>`,
  );

  // Eyes and eyebrows.
  const brow = colors.hair[hairAt === 0 ? 0 : 1][0];
  for (const q of sides) {
    const cx = 200 + q * spread;
    const height = ((female ? 7.4 : 6.8) - old - (narrow ? 0.6 : 0)) * open * (small ? 1.3 : 1);
    const [inner, outer] = [cx - q * 17, cx + q * 17];
    const corner = eye - (narrow ? 2.5 : 1);
    const shape = `M${d(inner)} ${eye + 2}Q${d(cx - q * 2)} ${d(eye - height * 1.75)} ${d(outer)} ${corner}Q${d(cx + q * 3)} ${d(eye + height * 1.25)} ${d(inner)} ${eye + 2}Z`;
    add(
      `<clipPath id="e${q + 1}"><path d="${shape}"/></clipPath><path d="${shape}" fill="${colors.eyeWhite}"/><g clip-path="url(#e${q + 1})"><circle cx="${d(cx + 1 + lookX)}" cy="${eye - 1 + lookY}" r="8.2" fill="${colors.eyes[eyeAt] ?? colors.eyes[0]}"/><circle cx="${d(cx + 1 + lookX)}" cy="${eye - 1 + lookY}" r="8.2" fill="none" stroke="#000" stroke-opacity=".55" stroke-width="1.6"/><circle cx="${d(cx + 1 + lookX)}" cy="${eye - 1 + lookY}" r="3.7" fill="${colors.dark[3]}"/><path d="M${d(cx - 19)} ${eye - 14}H${d(cx + 19)}V${eye - 4}Q${d(cx)} ${eye - 9} ${d(cx - 19)} ${eye - 3}Z" fill="#000" opacity=".28" ${blur(1)}/><circle cx="${d(cx - 2 + lookX)}" cy="${eye - 4 + lookY}" r="2.1" fill="#fff" opacity=".95"/></g>`,
    );
    add(
      `<path d="M${d(inner)} ${eye + 2}Q${d(cx - q * 2)} ${d(eye - height * 1.75)} ${d(outer + q * (female ? 4 : 1))} ${corner - (female ? 3 : 0)}" stroke="${colors.dark[1]}" stroke-width="${female ? 3.6 : 2.5}" fill="none" stroke-linecap="round"/><path d="M${d(inner + q * 4)} ${eye + 4}Q${d(cx + q * 3)} ${d(eye + height * 1.3)} ${d(outer)} ${corner + 1}" stroke="${shade}" stroke-width="1.6" fill="none"/>`,
    );
    if (!narrow)
      add(
        `<path d="M${d(inner + q * 2)} ${eye - 6}Q${d(cx)} ${d(eye - height * 1.75 - 7)} ${d(outer + q * 2)} ${corner - 6}" stroke="${shade}" stroke-width="2" fill="none" opacity=".85"/>`,
      );
    add(
      `<path d="M${d(inner + q * 2)} ${eye + 11}Q${d(cx + q * 2)} ${eye + 17} ${d(outer - q)} ${eye + 9}" stroke="${shade}" stroke-width="${d(2 + 2 * old)}" fill="none" opacity="${(0.25 + 0.5 * old).toFixed(2)}" ${blur(1)}/>`,
    );
    const thick = female || small ? 5 : 8;
    add(
      `<path d="M${d(inner - q * 3)} ${eye - 23 + inside}Q${d(cx)} ${d(eye - 31 - arch + inside * 0.4)} ${d(outer + q * 7)} ${eye - 18}Q${d(cx + q * 2)} ${d(eye - 31 + thick - arch + inside * 0.4)} ${d(inner - q * 3)} ${d(eye - 23 + thick * 0.8 + inside)}Z" fill="${brow}" opacity=".88"/>`,
    );
    for (let k = 0; k < 30; k++) {
      const t = k / 29;
      add(
        `<path d="M${d(inner - q * 2 + q * t * 40)} ${d(eye - 16 - 7 * Math.sin(Math.PI * t * 0.95) + t * 3 + inside * (1 - t) - arch * Math.sin(Math.PI * t) * 0.5)}l${q * 5} -4" stroke="${brow}" stroke-width="1.6" opacity=".3"/>`,
      );
    }
  }

  // Mouth.
  const [y, half, smile] = [279, (female ? 24 : 27) + stretch, mood ? bend : you ? 4 : 2.8];
  const lower = `M${202 - half} ${d(y - smile)}Q200 ${d(y + 3 + smile)} ${198 + half} ${d(y - smile)}Q212 ${y + 13} 200 ${y + 13}Q188 ${y + 13} ${202 - half} ${d(y - smile)}Z`;
  const [gap, teeth, tongue] = colors.mouth;
  const wideOpen = `<path d="M${195 - half} ${y - 9}Q200 ${y - 3} ${205 + half} ${y - 9}C${201 + half} ${y + 12} ${n(200 + half * 0.6)} ${y + 22} 200 ${y + 22}C${n(200 - half * 0.6)} ${y + 22} ${199 - half} ${y + 12} ${195 - half} ${y - 9}Z" fill="${gap}" stroke="${female ? lips : shade}" stroke-width="4" stroke-linejoin="round"/><path d="M${200 - half} ${y - 7}Q200 ${y - 1} ${200 + half} ${y - 7}Q${197 + half} ${y + 2} ${192 + half} ${y + 3}Q200 ${y + 8} ${208 - half} ${y + 3}Q${203 - half} ${y + 2} ${200 - half} ${y - 7}Z" fill="${teeth}"/><ellipse cx="200" cy="${y + 16}" rx="${n(half * 0.5)}" ry="4" fill="${tongue}"/>`;
  if (mood === "laugh") add(wideOpen);
  else
    add(
      `<path d="M${200 - half} ${d(y - smile)}Q188 ${y - 9} 195 ${y - 8}Q200 ${y - 5} 205 ${y - 8}Q212 ${y - 9} ${200 + half} ${d(y - smile)}Q200 ${d(y + 3 + smile)} ${200 - half} ${d(y - smile)}Z" fill="${female ? lips : shade}" opacity=".88"/><path d="${lower}" fill="${female ? lips : base}"/><path d="${lower}" fill="${colors.lipShade}" opacity="${female ? 0.15 : 0.22}"/><ellipse cx="196" cy="${y + 7}" rx="9" ry="2.2" fill="#fff" opacity="${female ? 0.35 : 0.16}" ${blur(1)}/><path d="M${198 - half} ${d(y - smile - 1)}Q188 ${y + 1} 200 ${d(y + 1 + smile * 0.5)}Q212 ${y + 1} ${202 + half} ${d(y - smile - 1)}" stroke="${colors.dark[2]}" stroke-width="2.2" fill="none" stroke-linecap="round" opacity=".85"/><ellipse cx="201" cy="${y + 20}" rx="16" ry="4" fill="${shade}" opacity=".55" ${blur(3)}/><ellipse cx="197" cy="${chin - 16}" rx="14" ry="8" fill="${light}" opacity=".35" ${blur(5)}/>`,
    );
  if (beard === "goatee")
    add(
      `<path d="M174 268Q200 256 226 268L228 300Q200 ${chin + 14} 172 300ZM180 274Q200 268 220 274Q222 290 200 294Q178 290 180 274Z" fill-rule="evenodd" fill="${hair}" opacity=".85" ${blur(2)}/>`,
    );
  if (beard === "full") {
    add(
      `<path d="M200 264C188 260 172 268 ${196 - half} 280C184 278 192 274 200 273C208 274 216 278 ${204 + half} 280C228 268 212 260 200 264Z" fill="${hair}" opacity=".95" ${blur(1)}/>`,
    );
    for (let k = 0; k < 40 * detail; k++) {
      const x = roll(-26, 26);
      add(
        `<path d="M${n(200 + x)} ${n(264 + Math.abs(x) * 0.25)}l${d(x * 0.12)} 9" stroke="${shine}" stroke-opacity=".5" stroke-width="1.2"/>`,
      );
    }
  }

  // Age.
  if (old > 0.1) {
    let lines = `<path d="M${196 - nose} 252Q${188 - half} 266 ${191 - half} 284M${204 + nose} 252Q${212 + half} 266 ${209 + half} 284" stroke-width="2.6" ${blur(1)}/>`;
    if (old > 0.4)
      lines += `<path d="M158 148Q200 141 242 148M164 162Q200 156 236 162" stroke-width="1.8" ${blur(1)}/><path d="M${d(178 - spread)} 204l-9 -5M${d(178 - spread)} 209l-10 1M${d(222 + spread)} 204l9 -5M${d(222 + spread)} 209l10 1" stroke-width="1.5"/>`;
    if (old > 0.75 && !female && !narrow) lines += `<path d="M196 178v12M204 178v12" stroke-width="1.6" ${blur(1)}/>`;
    add(
      `<g fill="none" stroke="${shade}" stroke-linecap="round" opacity="${Math.min(0.9, 0.25 + 0.7 * old).toFixed(2)}">${lines}</g>`,
    );
  }

  // Hair in front.
  const [T, U] = [left, right];
  const p = (x: number) => d(x);
  const round = `M${p(T - 8)} 212C${p(T - 22)} 118 ${p(T + 16)} 66 200 66C${p(U - 16)} 66 ${p(U + 22)} 118 ${p(U + 8)} 212C${p(U)} 172 ${p(U - 8)} 150 ${p(U - 20)} 136C${p(U - 50)} 122 ${p(T + 50)} 122 ${p(T + 20)} 136C${p(T + 8)} 150 ${p(T)} 172 ${p(T - 8)} 212Z`;
  const cropped = `M${p(T - 4)} 196C${p(T - 10)} 118 ${p(T + 24)} 76 200 75C${p(U - 24)} 76 ${p(U + 10)} 118 ${p(U + 4)} 196C${p(U + 1)} 170 ${p(U - 6)} 150 ${p(U - 14)} 136C${p(U - 40)} 122 ${p(T + 40)} 122 ${p(T + 14)} 136C${p(T + 6)} 150 ${p(T - 1)} 170 ${p(T - 4)} 196Z`;
  const front: Partial<Record<Cut, string>> = {
    short: `M${p(T - 6)} 206C${p(T - 16)} 120 ${p(T + 22)} 66 206 64C${p(U - 10)} 62 ${p(U + 18)} 118 ${p(U + 6)} 206C${p(U + 2)} 180 ${p(U - 2)} 160 ${p(U - 14)} 140C${p(U - 44)} 134 ${p(T + 70)} 142 ${p(T + 38)} 122C${p(T + 20)} 138 ${p(T + 4)} 160 ${p(T - 6)} 206Z`,
    quiff: `M${p(T - 5)} 200C${p(T - 14)} 122 ${p(T + 10)} 60 196 54C${p(U - 4)} 50 ${p(U + 16)} 110 ${p(U + 5)} 200C${p(U + 2)} 176 ${p(U - 4)} 156 ${p(U - 10)} 138C${p(U - 40)} 120 ${p(T + 60)} 122 ${p(T + 20)} 136C${p(T + 8)} 150 ${p(T)} 170 ${p(T - 5)} 200Z`,
    crew: cropped,
    curly: cropped,
    receding: `M${p(T - 5)} 214C${p(T - 14)} 130 ${p(T + 20)} 74 200 73C${p(U - 20)} 74 ${p(U + 14)} 130 ${p(U + 5)} 214C${p(U + 2)} 184 ${p(U - 2)} 164 ${p(U - 12)} 146C${p(U - 16)} 120 ${p(U - 34)} 104 200 100C${p(T + 34)} 104 ${p(T + 16)} 120 ${p(T + 12)} 146C${p(T + 2)} 164 ${p(T - 2)} 184 ${p(T - 5)} 214Z`,
    long: `M${p(T - 12)} 236C${p(T - 22)} 116 ${p(T + 18)} 62 200 62C${p(U - 18)} 62 ${p(U + 22)} 116 ${p(U + 12)} 236C${p(U + 6)} 190 ${p(U - 10)} 150 214 104C${p(T + 60)} 140 ${p(T + 8)} 168 ${p(T - 12)} 236Z`,
    wavy: `M${p(T - 14)} 244C${p(T - 26)} 112 ${p(T + 14)} 58 204 58C${p(U - 10)} 56 ${p(U + 26)} 112 ${p(U + 14)} 244C${p(U + 4)} 200 ${p(U + 2)} 168 ${p(U - 20)} 146C${p(U - 54)} 140 ${p(T + 84)} 128 ${p(T + 66)} 106C${p(T + 44)} 140 ${p(T + 10)} 156 ${p(T + 2)} 190C${p(T - 2)} 212 ${p(T - 6)} 226 ${p(T - 14)} 244Z`,
    bob: `M${p(T - 14)} 262C${p(T - 24)} 116 ${p(T + 14)} 60 200 60C${p(U - 14)} 60 ${p(U + 24)} 116 ${p(U + 14)} 262C${p(U - 2)} 236 ${p(U - 2)} 190 ${p(U - 10)} 156C${p(U - 50)} 160 ${p(T + 70)} 152 ${p(T + 48)} 128C${p(T + 30)} 150 ${p(T + 8)} 168 ${p(T + 4)} 196C${p(T + 2)} 230 ${p(T - 2)} 248 ${p(T - 14)} 262Z`,
    bun: `M${p(T - 5)} 202C${p(T - 14)} 118 ${p(T + 20)} 70 200 70C${p(U - 20)} 70 ${p(U + 14)} 118 ${p(U + 5)} 202C${p(U - 2)} 168 ${p(U - 20)} 132 200 112C${p(T + 20)} 132 ${p(T + 2)} 168 ${p(T - 5)} 202Z`,
    afro: round,
    curls: round,
  };
  if (cut === "bun") add(`<ellipse cx="206" cy="54" rx="34" ry="28" fill="url(#h)"/>`);
  const fringe = front[cut];
  if (fringe) {
    add(
      `<path d="${fringe}" fill="#000" opacity=".35" transform="translate(2 6)" ${blur(4)} clip-path="url(#c)"/><path d="${fringe}" fill="url(#h)"/>`,
    );
    if (cut === "afro" || cut === "curls" || cut === "curly") {
      const curl = () =>
        `M${n(roll(110, 290))} ${n(roll(64, 212))}q${n(roll(-6, 6))} ${n(roll(-8, 8))} ${n(roll(-8, 8))} ${n(roll(1, 10))}`;
      strands(fringe, 480, curl, 0.5, 1.8);
    } else {
      const parting = cut === "short" || cut === "bob" || cut === "wavy" ? T + 46 : 200;
      const lock = (k: number, count: number) => {
        const t = (k / count - 0.5) * 2;
        return `M${n(parting + t * 20 + roll(-4, 4))} ${n(72 + roll(-8, 24))}C${n(parting + t * 70)} ${n(84 + Math.abs(t) * 14)} ${n(200 + t * (w + 4))} ${n(120 + roll(-6, 10))} ${n(200 + t * (w + 16))} ${n(250 + roll(-20, 10))}`;
      };
      strands(fringe, 110, lock, 0.42, 1.5);
    }
  }
  if (cut === "bald")
    add(
      `<path d="M${p(T - 4)} 212C${p(T - 10)} 176 ${p(T - 2)} 156 ${p(T + 8)} 146C${p(T + 6)} 176 ${p(T + 6)} 196 ${p(T - 4)} 212ZM${p(U + 4)} 212C${p(U + 10)} 176 ${p(U + 2)} 156 ${p(U - 8)} 146C${p(U - 6)} 176 ${p(U - 6)} 196 ${p(U + 4)} 212Z" fill="${hair}" opacity=".8" ${blur(2)}/><ellipse cx="172" cy="112" rx="30" ry="14" fill="#fff" opacity=".28" ${blur(6)}/>`,
    );
  if (cut === "scarf")
    add(
      `<path d="M200 60C104 58 98 150 104 226C108 290 150 344 200 346C250 344 292 290 296 226C302 150 296 58 200 60ZM200 100C250 100 272 140 272 208C272 262 240 328 200 328C160 328 128 262 128 208C128 140 150 100 200 100Z" fill="${cloth}" fill-rule="evenodd"/><path d="M128 208C128 140 150 100 200 100C250 100 272 140 272 208" stroke="#000" stroke-opacity=".35" stroke-width="6" fill="none" ${blur(3)}/><path d="M100 300C140 362 260 362 300 300C330 350 366 400 380 480H20C34 400 70 350 100 300Z" fill="${cloth}"/><path d="M120 300C170 372 240 372 300 280M110 340C180 410 260 400 322 320" stroke="#000" stroke-opacity=".28" stroke-width="5" fill="none" ${blur(2)}/>`,
    );
  if (glasses)
    add(
      `<g fill="#fff" fill-opacity=".07" stroke="${colors.glasses}" stroke-width="4"><rect x="${d(175 - spread)}" y="${eye - 18}" width="50" height="37" rx="12"/><rect x="${d(175 + spread)}" y="${eye - 18}" width="50" height="37" rx="12"/><path d="M${d(225 - spread)} ${eye - 6}Q200 ${eye - 12} ${d(175 + spread)} ${eye - 6}M${d(175 - spread)} ${eye - 8}L${p(T - 2)} ${eye - 12}M${d(225 + spread)} ${eye - 8}L${p(U + 2)} ${eye - 12}" fill="none"/></g>`,
    );
  if (earrings && female && ["bun", "short", "curls", "afro"].includes(cut))
    for (const q of sides) add(`<circle cx="${d(200 + q * (w + 6))}" cy="252" r="4.5" fill="${colors.earring}"/>`);
  if (you && cut !== "scarf") add(`<circle cx="138" cy="440" r="6.5" fill="${colors.pin}"/>`);
  add("</svg>");
  return parts.join("");
}

const PREFIX = "face:";

/** The name of a generated portrait, to use where the kit asks for a person. */
export const faceKey = ({ looks, female, age, seed, you, mood, bare, plain }: Face): string =>
  `${PREFIX}${looks.join(",")}:${female ? 1 : 0}:${age}:${seed}:${you ? 1 : 0}:${mood ?? ""}:${bare ? 1 : 0}:${plain ? 1 : 0}`;

const drawn = new Map<string, string>();
const KEPT = 400;

/** The picture of a generated portrait, or nothing when it is the name of a file. */
export function facePicture(person: string, size: number): string | undefined {
  if (!person.startsWith(PREFIX)) return undefined;
  const detail = size > 120 ? 1 : 0.3;
  const key = `${detail}${person}`;
  const known = drawn.get(key);
  if (known) return known;
  const [looks = "", female, age, seed, you, mood, bare, plain] = person.slice(PREFIX.length).split(":");
  const svg = face(
    {
      looks: looks.split(",").map(Number),
      female: female === "1",
      age: Number(age),
      seed: Number(seed),
      you: you === "1",
      mood: moods.find((one) => one === mood),
      bare: bare === "1",
      plain: plain === "1",
    },
    detail,
  );
  const picture = `data:image/svg+xml,${encodeURIComponent(svg)}`;
  if (drawn.size >= KEPT) drawn.delete(drawn.keys().next().value!);
  drawn.set(key, picture);
  return picture;
}
