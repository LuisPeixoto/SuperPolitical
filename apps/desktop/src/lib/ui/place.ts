import { sceneColors as colors } from "../tokens.ts";

/** The places where something happens. Each one is drawn from nothing but shapes, and changes with the hour. */
export const places = [
  "office",
  "car",
  "gate",
  "home",
  "kitchen",
  "street",
  "plenary",
  "school",
  "hospital",
  "square",
  "door",
  "phone",
  "party",
  "letter",
  "yard",
  "palace",
  "elevator",
  "bus",
] as const;
export type PlaceSet = (typeof places)[number];

const [W, H] = [1920, 1080];
const [black, white] = ["#000", "#fff"];

/** Small and always the same for the same place. */
function dice(seed: number) {
  let state = (seed * 1664525 + 1013904223) >>> 0;
  return (from: number, to: number) => {
    state = (state * 1664525 + 1013904223) >>> 0;
    return from + (state / 4294967296) * (to - from);
  };
}

type Roll = ReturnType<typeof dice>;
const n = (value: number) => String(Math.round(value));
const box = (x: number, y: number, w: number, h: number, fill: string, more = "") =>
  `<rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" fill="${fill}" ${more}/>`;
const ball = (x: number, y: number, r: number, fill: string, more = "") =>
  `<circle cx="${n(x)}" cy="${n(y)}" r="${n(r)}" fill="${fill}" ${more}/>`;
const line = (d: string, color: string, width: number, more = "") =>
  `<path d="${d}" stroke="${color}" stroke-width="${width}" fill="none" stroke-linecap="round" ${more}/>`;
const many = (count: number, one: (k: number) => string) => Array.from({ length: count }, (_, k) => one(k)).join("");

/** Buildings side by side, with some lights on. More of them at night. */
function city(roll: Roll, from: number, to: number, base: number, tall: number, tone: string, lit: number): string {
  let out = "";
  for (let x = from; x < to;) {
    const [w, h] = [roll(74, 148), roll(tall * 0.34, tall)];
    out += box(x, base - h, w, h + 4, tone);
    let lights = "";
    for (let wx = x + 12; wx < x + w - 14; wx += 22)
      for (let wy = base - h + 16; wy < base - 22; wy += 30)
        if (roll(0, 1) < lit) lights += `M${n(wx)} ${n(wy)}h9v13h-9z`;
    if (lights) out += `<path d="${lights}" fill="${colors.light[0]}" opacity=".7"/>`;
    x += w + roll(2, 7);
  }
  return out;
}
const rain = (roll: Roll, count: number) =>
  `<g stroke="${white}" stroke-opacity=".2" stroke-width="2">${many(count, () => {
    const [x, y] = [roll(0, W), roll(0, H)];
    return `<path d="M${n(x)} ${n(y)}l-10 40"/>`;
  })}</g>`;
/** A window of a room, with what is outside. */
const view = (roll: Roll, x: number, y: number, w: number, h: number, hour: number) => {
  const id = `w${n(x)}`;
  return `<clipPath id="${id}"><rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}"/></clipPath><g clip-path="url(#${id})">${box(x, y, w, h, colors.sky[hour]!)}${ball(x + w * 0.7, y + h * 0.36, 44, colors.light[hour]!, 'opacity=".8"')}${city(roll, x - 20, x + w + 20, y + h, h * 0.6, colors.block[0], hour === 2 ? 0.4 : 0.14)}</g><rect x="${n(x)}" y="${n(y)}" width="${n(w)}" height="${n(h)}" fill="none" stroke="${colors.wood[1]}" stroke-width="14"/>${line(`M${n(x + w / 2)} ${n(y)}V${n(y + h)}`, colors.wood[1], 10)}`;
};
const room = (hour: number, base = 860) =>
  box(0, 0, W, base, colors.wall[hour]!) +
  box(0, base, W, H - base, colors.floor[1]) +
  box(0, base - 12, W, 12, colors.floor[2]);
const lamp = (x: number, y: number, r = 260) =>
  `${ball(x, y, r, colors.light[0], 'opacity=".07"')}${ball(x, y, r * 0.55, colors.light[0], 'opacity=".09"')}`;
const sky = (hour: number) =>
  box(0, 0, W, H, colors.sky[hour]!) +
  ball([330, 1500, 1540][hour]!, [300, 380, 220][hour]!, [92, 78, 48][hour]!, colors.light[hour]!, 'opacity=".85"');
const crowd = (roll: Roll, y: number, count: number, tone: string, size = 34) =>
  many(count, (k) => {
    const [x, up] = [(W / count) * k + roll(-18, 18), roll(-22, 22)];
    return `<g fill="${tone}">${ball(x, y + up, size, tone)}<path d="M${n(x - size * 1.8)} ${H}V${n(y + up + size * 2.6)}q0 -${n(size * 1.5)} ${n(size * 1.8)} -${n(size * 1.5)}t${n(size * 1.8)} ${n(size * 1.5)}V${H}Z"/></g>`;
  });

const drawings: Record<PlaceSet, (roll: Roll, hour: number, rank: number) => string> = {
  office: (roll, hour, rank) =>
    room(hour) +
    view(roll, 1180, 130, 560, 430, hour) +
    box(120, 150, 330, 560, colors.wood[0]) +
    many(
      4,
      (row) =>
        box(136, 170 + row * 134, 298, 116, colors.floor[2]) +
        many(13, (k) =>
          box(
            146 + k * 21,
            182 + row * 134 + roll(0, 22),
            16,
            104 - roll(0, 22),
            [colors.cloth[0], colors.cloth[1], colors.cloth[2], colors.wood[2]][Math.floor(roll(0, 4))]!,
          ),
        ),
    ) +
    lamp(960, 640) +
    `<path d="M0 ${H}V900H${W}V${H}Z" fill="${colors.wood[0]}"/>` +
    box(0, 890, W, 18, colors.wood[1]) +
    box(1380, 840, 190, 14, colors.paper[1]) +
    box(1392, 826, 176, 14, colors.paper[0]) +
    // The room grows with the office: boxes and a fan for who begins, flags and a tall clock for who governs a country.
    (rank === 0
      ? box(560, 790, 150, 104, colors.wood[2]) +
        box(590, 700, 120, 90, colors.wood[1]) +
        box(560, 822, 150, 12, colors.paper[1])
      : many(rank, (k) => {
          const x = 560 + k * 130;
          return `${box(x, 250, 10, 610, colors.light[0], 'opacity=".7"')}<path d="M${x + 10} 262q60 40 96 10q10 190 -20 330q-40 -40 -76 -20Z" fill="${[colors.leaf[1], colors.cloth[1], colors.cloth[0]][k % 3]}"/>${ball(x + 5, 244, 11, colors.light[0])}`;
        })),
  car: (roll, hour) =>
    box(0, 0, W, H, colors.sky[hour]!) +
    city(roll, -10, W, 700, 380, colors.block[1], hour === 2 ? 0.34 : 0.1) +
    box(0, 690, W, 200, colors.floor[1]) +
    many(8, (k) =>
      ball(
        150 + k * 250 + roll(-60, 60),
        720 + roll(-24, 30),
        roll(28, 62),
        [colors.light[0], colors.light[1], colors.water[1]][k % 3]!,
        'opacity=".3"',
      ),
    ) +
    rain(roll, 70) +
    `<path d="M0 0H${W}V62Q960 104 0 62Z" fill="${colors.floor[2]}"/><path d="M0 ${H}V880Q960 776 ${W} 880V${H}Z" fill="${colors.floor[2]}"/><path d="M880 60h50l-14 770h-26Z" fill="${colors.floor[2]}"/>` +
    line("M330 1080A250 250 0 0 1 830 1080", colors.metal[0], 34) +
    line("M1240 850Q1460 700 1700 812", black, 9, 'opacity=".6"'),
  gate: (roll, hour) =>
    sky(hour) +
    many(3, (k) => {
      const x = 240 + k * 640;
      return `${line(`M${x} 700V250M${x - 120} 268H${x + 260}M${x} 250L${x + 260} 268M${x + 210} 268v120`, colors.block[2], 16)}`;
    }) +
    box(0, 560, W, 330, colors.block[0]) +
    many(9, (k) =>
      box(
        roll(0, W - 200),
        600 + (k % 3) * 74,
        200,
        66,
        [colors.cloth[0], colors.cloth[1], colors.metal[1]][k % 3]!,
        'opacity=".6"',
      ),
    ) +
    box(0, 880, W, 200, colors.floor[1]) +
    many(25, (k) => box(k * 80, 350, 12, 560, colors.metal[0])) +
    box(0, 372, W, 16, colors.metal[1]) +
    box(0, 836, W, 18, colors.metal[1]) +
    rain(roll, 60) +
    crowd(roll, 900, 15, colors.floor[2], 40),
  home: (roll, hour) =>
    room(hour) +
    view(roll, 1220, 150, 420, 360, hour) +
    lamp(430, 420, 340) +
    `<path d="M370 330h120l44 104H326Z" fill="${colors.light[0]}" opacity=".75"/>` +
    line("M430 434V860", colors.wood[1], 12) +
    `<path d="M560 860V640q0 -46 46 -46H1120q46 0 46 46V860Z" fill="${colors.cloth[1]}"/>` +
    box(530, 700, 72, 170, colors.cloth[1]) +
    box(1124, 700, 72, 170, colors.cloth[1]) +
    box(610, 730, 506, 70, black, 'opacity=".16"') +
    many(
      3,
      (k) =>
        box(700 + k * 130, 250 + (k % 2) * 34, 92, 116, colors.wood[1]) +
        box(710 + k * 130, 260 + (k % 2) * 34, 72, 96, colors.paper[1], 'opacity=".6"'),
    ),
  kitchen: (roll, hour) =>
    room(hour) +
    view(roll, 1160, 170, 360, 290, hour) +
    `<g stroke="${black}" stroke-opacity=".18" stroke-width="3">${many(24, (k) => `<path d="M${k * 80} 470V700"/>`)}${many(3, (k) => `<path d="M0 ${470 + k * 78}H${W}"/>`)}</g>` +
    box(0, 690, W, 26, colors.wood[2]) +
    box(0, 716, W, 170, colors.wood[1]) +
    many(8, (k) => box(20 + k * 240, 736, 216, 130, colors.wood[0])) +
    box(180, 180, 320, 210, colors.wood[1]) +
    line("M860 0V220", colors.metal[0], 6) +
    `<path d="M790 292q0 -72 70 -72t70 72Z" fill="${colors.metal[1]}"/>` +
    lamp(860, 330, 420) +
    `<path d="M1280 690v-60q0 -14 14 -14h112q14 0 14 14v60Z" fill="${colors.metal[2]}"/>` +
    line("M1330 600q-10 -22 4 -40t2 -40", white, 5, 'opacity=".2"'),
  street: (roll, hour) =>
    sky(hour) +
    city(roll, -10, W, 660, 250, colors.block[0], hour === 2 ? 0.4 : 0.12) +
    many(6, (k) => {
      const [x, y, tone] = [
        k * 330 - 20,
        470 + roll(-40, 40),
        [colors.cloth[0], colors.cloth[1], colors.cloth[2], colors.wall[0], colors.wood[2], colors.metal[1]][k]!,
      ];
      return `${box(x, y, 316, 890 - y, tone, 'opacity=".72"')}<path d="M${x - 14} ${n(y)}L${x + 158} ${n(y - 76)}L${x + 330} ${n(y)}Z" fill="${colors.wood[1]}"/>${box(x + 40, 660, 84, 230, colors.wood[0])}${box(x + 180, y + 90, 90, 90, hour === 2 ? colors.light[0] : colors.floor[1], 'opacity=".75"')}`;
    }) +
    line(`M0 300Q960 380 ${W} 280M0 330Q960 420 ${W} 312`, black, 4, 'opacity=".5"') +
    box(0, 880, W, 200, colors.water[0]) +
    many(16, () =>
      line(`M${n(roll(0, W))} ${n(roll(910, 1060))}h${n(roll(50, 190))}`, colors.water[1], 5, 'opacity=".7"'),
    ),
  plenary: (_, hour) =>
    box(0, 0, W, H, colors.wall[hour]!) +
    many(13, (k) => box(k * 160, 0, 74, 620, black, 'opacity=".12"')) +
    `<path d="M560 620V330q0 -30 30 -30h740q30 0 30 30V620Z" fill="${colors.wood[1]}"/>` +
    `<g stroke="${colors.light[0]}" stroke-opacity=".6" stroke-width="12" fill="none"><path d="M900 470a60 60 0 0 0 120 0M868 470a92 92 0 0 0 184 0"/></g>` +
    many(4, (row) => {
      const y = 660 + row * 108;
      return `<path d="M-40 ${y + 150}Q960 ${y - 50} 1960 ${y + 150}V${y + 260}Q960 ${y + 50} -40 ${y + 260}Z" fill="${[colors.wood[2], colors.wood[1], colors.wood[0], colors.floor[2]][row]}"/>${many(15, (k) => ball(90 + k * 124 + (row % 2) * 50, y + 74 + Math.abs(k - 7) ** 2 * 1.7, 26, colors.floor[2], 'opacity=".55"'))}`;
    }),
  school: (roll) =>
    room(0) +
    `<path d="M0 0H${W}V96${many(16, (k) => `Q${n(W - 60 - k * 120)} 150 ${n(W - 120 - k * 120)} 96`)}Z" fill="${colors.cloth[0]}"/>` +
    `<path d="M0 0H250Q210 420 270 780H0ZM${W} 0H1670Q1710 420 1650 780H${W}Z" fill="${colors.cloth[0]}"/>` +
    `<path d="M700 780q-20 -210 30 -330" stroke="${colors.wood[2]}" stroke-width="60" fill="none"/>` +
    many(9, () => ball(roll(560, 900), roll(260, 470), roll(56, 96), colors.leaf[1])) +
    ball(1300, 300, 78, colors.light[0]) +
    many(
      5,
      (k) =>
        `<path d="M${430 + k * 210} 96L${520 + k * 210} 160L${610 + k * 210} 96Z" fill="${[colors.light[0], colors.light[1], colors.water[1]][k % 3]}" opacity=".8"/>`,
    ) +
    box(0, 780, W, 40, colors.wood[2]) +
    box(0, 820, W, 260, colors.floor[2]) +
    crowd(roll, 910, 13, colors.block[0], 42),
  hospital: (roll, hour) =>
    room(hour, 820) +
    view(roll, 220, 160, 360, 330, hour) +
    box(1200, 210, 170, 170, colors.paper[0], 'opacity=".9"') +
    `<path d="M1265 235h40v40h40v40h-40v40h-40v-40h-40v-40h40Z" fill="${colors.light[1]}"/>` +
    box(620, 640, 760, 60, colors.paper[0]) +
    box(600, 520, 26, 330, colors.metal[2]) +
    box(1380, 600, 22, 250, colors.metal[2]) +
    box(640, 596, 170, 54, white, 'opacity=".85"') +
    box(620, 696, 760, 90, colors.water[0]) +
    line("M1500 850V250h90", colors.metal[2], 9) +
    box(1562, 260, 56, 96, colors.water[1], 'opacity=".7"'),
  square: (roll, hour) =>
    sky(hour) +
    city(roll, -10, W, 690, 230, colors.block[0], hour === 2 ? 0.4 : 0.12) +
    box(0, 686, W, 394, colors.floor[0]) +
    many(5, (k) => {
      const x = 130 + k * 420 + roll(-40, 40);
      return `${box(x - 13, 480, 26, 260, colors.wood[1])}${many(6, () => ball(x + roll(-92, 92), roll(330, 500), roll(48, 88), colors.leaf[k % 2]!))}`;
    }) +
    many(
      2,
      (k) =>
        `<g fill="${colors.wood[2]}">${box(620 + k * 640, 760, 300, 20, colors.wood[2])}${box(620 + k * 640, 710, 300, 18, colors.wood[2])}${box(646 + k * 640, 780, 14, 66, colors.metal[0])}${box(880 + k * 640, 780, 14, 66, colors.metal[0])}</g>`,
    ) +
    many(7, (k) => line(`M${k * 330 - 80} ${H}L${620 + k * 110} 700`, black, 3, 'opacity=".14"')),
  door: (roll, hour) =>
    box(0, 0, W, H, colors.wall[2]) +
    box(0, 930, W, 150, colors.floor[1]) +
    box(430, 60, 760, 880, colors.wood[1]) +
    box(470, 100, 680, 840, colors.sky[hour]!) +
    `<g>${city(roll, 480, 1130, 760, 260, colors.block[0], 0.3).replace(/<rect/g, "<rect")}</g>` +
    box(470, 756, 680, 184, colors.floor[2]) +
    box(1150, 60, 90, 880, colors.wall[2]) +
    box(330, 60, 140, 880, colors.wall[2]) +
    box(430, 60, 40, 880, colors.wood[1]) +
    box(1150, 60, 40, 880, colors.wood[1]) +
    `<path d="M1190 60L1470 0V1080L1190 940Z" fill="${colors.wood[2]}"/>` +
    ball(1232, 520, 17, colors.light[0]) +
    `<g opacity=".8">${rain(roll, 40)}</g>` +
    `<path d="M470 940H1150L1420 1080H200Z" fill="${colors.light[2]}" opacity=".07"/>` +
    lamp(810, 120, 330),
  phone: (roll, hour) =>
    room(hour) +
    view(roll, 1250, 130, 440, 460, 2) +
    box(0, 760, W, 320, colors.wood[0]) +
    box(0, 750, W, 18, colors.wood[1]) +
    `<rect x="150" y="640" width="260" height="126" rx="26" fill="${colors.metal[0]}"/><path d="M128 640q0 -76 152 -76t152 76q0 22 -28 22h-34q-20 0 -20 -30H210q0 30 -20 30h-34q-28 0 -28 -22Z" fill="${colors.metal[1]}"/>` +
    ball(280, 706, 36, colors.metal[2]) +
    line("M410 730q90 20 60 90t120 60", colors.metal[1], 8) +
    lamp(980, 520, 420),
  party: (roll, hour) =>
    room(hour) +
    many(
      7,
      (k) =>
        `<path d="M${k * 290 - 20} 0h200l-26 170h-148Z" fill="${[colors.cloth[0], colors.wall[0], colors.cloth[2]][k % 3]}" opacity=".7"/>`,
    ) +
    box(640, 250, 640, 330, colors.floor[2]) +
    `<g stroke="${colors.light[1]}" stroke-opacity=".8" stroke-width="16" fill="none"><path d="M890 420a70 70 0 0 0 140 0M850 420a110 110 0 0 0 220 0"/></g>` +
    many(5, (k) => ball(860 + k * 50, 350 - Math.abs(k - 2) * -12, 9, colors.light[2])) +
    box(0, 730, W, 24, colors.wood[2]) +
    box(0, 754, W, 326, colors.wood[1]) +
    many(6, (k) => `<path d="M${220 + k * 280} 730l8 -58h46l8 58Z" fill="${colors.paper[0]}" opacity=".85"/>`) +
    many(4, (k) => box(300 + k * 340, 716, 110, 14, colors.paper[1])),
  letter: (roll, hour) =>
    box(0, 0, W, H, colors.wood[0]) +
    many(9, (k) =>
      line(`M0 ${60 + k * 124}Q960 ${50 + k * 124 + roll(-26, 26)} ${W} ${64 + k * 124}`, black, 3, 'opacity=".2"'),
    ) +
    lamp(640, 420, 620) +
    `<g transform="rotate(-5 560 560)">${box(250, 170, 640, 780, colors.paper[0])}${many(14, (k) => box(320, 270 + k * 42, k % 5 === 4 ? 260 : roll(430, 510), 9, colors.metal[1], 'opacity=".34"'))}${line("M330 890q40 -46 70 0t70 -8t90 4", colors.cloth[1], 6)}</g>` +
    `<g transform="rotate(8 1400 850)"><rect x="1120" y="720" width="560" height="330" fill="${colors.paper[1]}"/>${line("M1120 720L1400 910L1680 720", colors.wood[2], 5)}</g>` +
    (hour === 2 ? box(0, 0, W, H, black, 'opacity=".24"') : ""),
  yard: (roll, hour) =>
    sky(hour) +
    many(12, () => ball(roll(0, W), roll(470, 620), roll(90, 170), colors.leaf[Math.floor(roll(0, 2))]!)) +
    box(0, 590, W, 150, colors.wall[0]) +
    many(24, (k) => box(k * 80, 590, 3, 150, black, 'opacity=".25"')) +
    box(0, 736, W, 344, colors.leaf[0]) +
    line("M80 420Q560 520 1080 402", colors.paper[1], 4) +
    many(
      5,
      (k) =>
        `<path d="M${190 + k * 170} ${462 - Math.abs(k - 2) * 12}h110v140h-110Z" fill="${[colors.paper[0], colors.cloth[0], colors.cloth[1], colors.cloth[2], colors.paper[1]][k]}" opacity=".9"/>`,
    ) +
    `<ellipse cx="960" cy="900" rx="560" ry="74" fill="${colors.wood[2]}"/><ellipse cx="960" cy="890" rx="560" ry="74" fill="${colors.paper[0]}" opacity=".9"/>` +
    `<path d="M880 880v-58q0 -20 80 -20t80 20v58q-80 26 -160 0Z" fill="${colors.wood[1]}"/><ellipse cx="960" cy="822" rx="80" ry="20" fill="${colors.wood[2]}"/>` +
    many(4, (k) => ball(620 + k * 230 + (k > 1 ? 60 : 0), 892, 34, white, 'opacity=".8"')),
  palace: (roll, hour) =>
    room(hour, 880) +
    many(3, (k) => {
      const x = 250 + k * 520;
      return `<path d="M${x} 700V300a130 130 0 0 1 260 0V700Z" fill="${colors.sky[hour]}"/>${city(roll, x + 6, x + 170, 700, 110, colors.block[0], hour === 2 ? 0.4 : 0.1)}<path d="M${x} 700V300a130 130 0 0 1 260 0V700Z" fill="none" stroke="${colors.wood[2]}" stroke-width="16"/>${line(`M${x + 130} 170V700`, colors.wood[2], 9)}<path d="M${x - 70} 110h92q-30 300 0 620h-92ZM${x + 330} 110h-92q30 300 0 620h92Z" fill="${colors.cloth[0]}"/>`;
    }) +
    lamp(960, 200, 460) +
    line("M960 0V120", colors.light[0], 5, 'opacity=".5"') +
    many(7, (k) => ball(840 + k * 40, 150 + (3 - Math.abs(k - 3)) * 12, 9, colors.light[0])) +
    `<path d="M300 ${H}L560 880H1360L1620 ${H}Z" fill="${colors.cloth[0]}" opacity=".6"/>`,
  elevator: () =>
    box(0, 0, W, H, colors.metal[0]) +
    many(8, (k) => box(k * 240, 0, 236, H, k % 2 ? colors.metal[1] : colors.metal[0], 'opacity=".75"')) +
    box(0, 620, W, 20, colors.metal[2]) +
    box(0, 0, W, 90, colors.floor[2]) +
    box(700, 26, 520, 34, colors.light[0], 'opacity=".8"') +
    box(1150, 200, 96, 330, colors.floor[2]) +
    many(5, (k) => ball(1198, 246 + k * 60, 17, k === 1 ? colors.light[1] : colors.metal[2])) +
    box(0, 960, W, 120, colors.floor[2]) +
    lamp(960, 60, 620),
  bus: (roll, hour) =>
    box(0, 0, W, H, colors.metal[0]) +
    many(4, (k) => {
      const [x, id] = [30 + k * 480, `b${k}`];
      return `<clipPath id="${id}"><rect x="${x}" y="190" width="420" height="380" rx="26"/></clipPath><g clip-path="url(#${id})">${box(x, 190, 420, 380, colors.sky[hour]!)}${city(roll, x - 10, x + 430, 570, 230, colors.block[0], hour === 2 ? 0.4 : 0.14)}</g>`;
    }) +
    box(0, 110, W, 14, colors.light[0], 'opacity=".75"') +
    many(
      10,
      (k) =>
        line(`M${110 + k * 190} 122v52`, colors.metal[2], 6) +
        `<rect x="${92 + k * 190}" y="170" width="36" height="42" rx="9" fill="none" stroke="${colors.light[0]}" stroke-width="7"/>`,
    ) +
    many(3, (k) => box(500 + k * 480, 110, 14, 970, colors.light[0], 'opacity=".6"')) +
    box(0, 610, W, 470, colors.metal[1]) +
    many(6, (k) => `<rect x="${40 + k * 320}" y="690" width="270" height="420" rx="34" fill="${colors.cloth[1]}"/>`) +
    crowd(roll, 800, 9, colors.floor[2], 58),
};

const drawn = new Map<string, string>();

/** The picture of a place at an hour: 0 is the morning, 1 the afternoon and 2 the evening. `rank` is the size of the office, and in tense days it is darker and it rains. */
export function placePicture(set: string, hour: number, seed = 1, rank = 0, tense = false): string {
  const draw = drawings[set as PlaceSet] ?? drawings.office;
  const at = hour === 0 || hour === 1 ? hour : 2;
  const key = `${set}${at}${seed}:${rank}${tense}`;
  const known = drawn.get(key);
  if (known) return known;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMax slice">${draw(dice(seed + 7), at, rank)}${tense ? `${box(0, 0, W, H, black, 'opacity=".22"')}${rain(dice(seed), 46)}` : ""}</svg>`;
  const picture = `data:image/svg+xml,${encodeURIComponent(svg)}`;
  if (drawn.size > 60) drawn.clear();
  drawn.set(key, picture);
  return picture;
}
