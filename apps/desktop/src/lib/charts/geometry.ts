/** The arithmetic of the charts, apart from the drawing so it can be tested. Coordinates go right and down, as in SVG. */
export interface Point {
  x: number;
  y: number;
}

const round = (value: number) => Math.round(value * 10) / 10;
export const path = (points: readonly Point[], closed = false) =>
  points.length ? `M${points.map((p) => `${round(p.x)} ${round(p.y)}`).join("L")}${closed ? "Z" : ""}` : "";

/** Places a value between two limits on a line of pixels. An empty range puts everything in the middle instead of failing. */
export function scale(from: number, to: number, start: number, end: number): (value: number) => number {
  return (value) => (from === to ? (start + end) / 2 : start + ((value - from) / (to - from)) * (end - start));
}

export function line(values: readonly number[], x: (index: number) => number, y: (value: number) => number): Point[] {
  return values.map((value, index) => ({ x: x(index), y: y(value) }));
}

export interface Seat extends Point {
  /** Position in the reading order, from left to right. */
  index: number;
}

/** Seats in concentric arcs, in the order a chamber is read: from the left wing to the right wing. */
export function hemicycle(total: number, rows: number, inner: number, outer: number): Seat[] {
  if (total <= 0) return [];
  const count = Math.max(1, Math.min(rows, total));
  const radii = Array.from({ length: count }, (_, i) =>
    count === 1 ? outer : inner + ((outer - inner) * i) / (count - 1),
  );
  const sum = radii.reduce((a, b) => a + b, 0);
  const perRow = radii.map((radius) => Math.round((total * radius) / sum));
  perRow[count - 1]! += total - perRow.reduce((a, b) => a + b, 0);
  const seats = radii.flatMap((radius, row) =>
    Array.from({ length: perRow[row]! }, (_, i) => {
      const angle = perRow[row] === 1 ? Math.PI / 2 : Math.PI * (1 - i / (perRow[row]! - 1));
      return { angle, x: radius * Math.cos(angle), y: -radius * Math.sin(angle) };
    }),
  );
  return seats.sort((a, b) => b.angle - a.angle || a.y - b.y).map(({ x, y }, index) => ({ x, y, index }));
}

export interface Arc {
  length: number;
  offset: number;
}

/** Slices of a ring as lengths of its circumference, with a small gap between them. */
export function ring(values: readonly number[], circumference: number, gap: number): Arc[] {
  const total = values.reduce((a, b) => a + Math.max(0, b), 0);
  let offset = 0;
  return values.map((value) => {
    const share = total ? (circumference * Math.max(0, value)) / total : 0;
    const arc = { length: Math.max(0, share - gap), offset };
    offset += share;
    return arc;
  });
}

/** Points of a figure with one corner per value, starting at the top. */
export function polygon(values: readonly number[], max: number, radius: number): Point[] {
  return values.map((value, i) => {
    const angle = (i * 2 * Math.PI) / values.length;
    const reach = (radius * Math.min(max, Math.max(0, value))) / max;
    return { x: reach * Math.sin(angle), y: -reach * Math.cos(angle) };
  });
}

export interface Tile {
  x: number;
  y: number;
  width: number;
  height: number;
  index: number;
}

/** Rectangles whose area is the value, kept as close to squares as possible (Bruls, Huizing and van Wijk, 2000). */
export function treemap(values: readonly number[], width: number, height: number): Tile[] {
  const total = values.reduce((a, b) => a + Math.max(0, b), 0);
  if (!total || width <= 0 || height <= 0) return [];
  const items = values
    .map((value, index) => ({ area: (Math.max(0, value) / total) * width * height, index }))
    .filter((item) => item.area > 0);
  items.sort((a, b) => b.area - a.area);
  const tiles: Tile[] = [];
  let [x, y, w, h] = [0, 0, width, height];
  const worst = (row: readonly { area: number }[], side: number) => {
    const sum = row.reduce((a, b) => a + b.area, 0);
    return Math.max(
      ...row.map((item) => Math.max((side * side * item.area) / (sum * sum), (sum * sum) / (side * side * item.area))),
    );
  };
  while (items.length) {
    const side = Math.min(w, h);
    const row = [items.shift()!];
    while (items.length && worst([...row, items[0]!], side) <= worst(row, side)) row.push(items.shift()!);
    const depth = row.reduce((a, b) => a + b.area, 0) / side;
    let along = 0;
    for (const item of row) {
      const length = item.area / depth;
      tiles.push(
        w >= h
          ? { x, y: y + along, width: depth, height: length, index: item.index }
          : { x: x + along, y, width: length, height: depth, index: item.index },
      );
      along += length;
    }
    if (w >= h) [x, w] = [x + depth, w - depth];
    else [y, h] = [y + depth, h - depth];
  }
  return tiles;
}

/** The straight line that best follows a cloud of points, and how closely (from −1 to 1). */
export function trend(points: readonly Point[]): { slope: number; start: number; strength: number } {
  const n = points.length;
  const [mx, my] = [points.reduce((a, p) => a + p.x, 0) / n, points.reduce((a, p) => a + p.y, 0) / n];
  let [xx, yy, xy] = [0, 0, 0];
  for (const p of points) {
    xx += (p.x - mx) ** 2;
    yy += (p.y - my) ** 2;
    xy += (p.x - mx) * (p.y - my);
  }
  const slope = xx ? xy / xx : 0;
  return { slope, start: my - slope * mx, strength: xx && yy ? xy / Math.sqrt(xx * yy) : 0 };
}
