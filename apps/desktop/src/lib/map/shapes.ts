import type { Feature, FeatureCollection, MultiLineString, MultiPolygon } from "geojson";

/** The outlines of the regions and the borders between them, from the numbers of the engine to what the map draws. */

export const coast = 0;
export const countryBorder = 1;
export const regionBorder = 2;
const NOBODY = 0xffffffff;

type Point = [number, number];
export interface Shapes {
  /** One shape for each region that has an outline. The id is the region. */
  regions: FeatureCollection<MultiPolygon>;
  borders: FeatureCollection<MultiLineString>;
  /** Each line with the regions at its sides, to draw the outline of any group of them. */
  lines: { points: Point[]; sides: [number, number] }[];
}

/** Twice the area. The outlines of land go clockwise and are negative; the holes go the other way. */
export function area(ring: readonly Point[]): number {
  let sum = 0;
  for (let i = 0; i < ring.length; i++) {
    const [ax, ay] = ring[i]!;
    const [bx, by] = ring[(i + 1) % ring.length]!;
    sum += ax * by - bx * ay;
  }
  return sum;
}

export function contains(ring: readonly Point[], [x, y]: Point): boolean {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const [ax, ay] = ring[i]!;
    const [bx, by] = ring[j]!;
    if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) inside = !inside;
  }
  return inside;
}

export function readShapes(buffer: ArrayBuffer): Shapes {
  const [outlines = 0, outlineNumbers = 0, lineCount = 0, lineNumbers = 0] = new Uint32Array(buffer, 0, 4);
  let at = 16;
  const next = (count: number) => {
    const part = new Uint32Array(buffer, at, count);
    at += count * 4;
    return part;
  };
  const [points, owners, linePoints, kinds, sides] = [
    next(outlines),
    next(outlines),
    next(lineCount),
    next(lineCount),
    next(lineCount * 2),
  ];
  const all = new Int32Array(buffer, at, outlineNumbers);
  const allLines = new Int32Array(buffer, at + outlineNumbers * 4, lineNumbers);
  const read = (numbers: Int32Array, from: number, count: number): Point[] =>
    Array.from({ length: count }, (_, i) => [numbers[from + i * 2]! / 1e5, numbers[from + i * 2 + 1]! / 1e5]);

  const land = new Map<number, Point[][][]>();
  const holes: [number, Point[]][] = [];
  let start = 0;
  for (let i = 0; i < outlines; i++) {
    const ring = read(all, start, points[i]!);
    start += points[i]! * 2;
    const owner = owners[i]!;
    if (area(ring) > 0) holes.push([owner, ring]);
    else land.set(owner, [...(land.get(owner) ?? []), [ring]]);
  }
  for (const [owner, hole] of holes)
    land
      .get(owner)
      ?.find(([outer]) => contains(outer!, hole[0]!))
      ?.push(hole);

  const lines: Shapes["lines"] = [];
  const byKind: Point[][][] = [[], [], []];
  start = 0;
  for (let i = 0; i < lineCount; i++) {
    const line = read(allLines, start, linePoints[i]!);
    start += linePoints[i]! * 2;
    lines.push({ points: line, sides: [sides[i * 2]!, sides[i * 2 + 1]!] });
    byKind[kinds[i]!]!.push(line);
  }
  const closed = (ring: Point[]) => [...ring, ring[0]!];
  return {
    regions: {
      type: "FeatureCollection",
      features: [...land].map(([id, polygons]) => ({
        type: "Feature",
        id,
        properties: {},
        geometry: { type: "MultiPolygon", coordinates: polygons.map((polygon) => polygon.map(closed)) },
      })),
    },
    borders: {
      type: "FeatureCollection",
      features: byKind.map((coordinates, kind) => ({
        type: "Feature",
        properties: { kind },
        geometry: { type: "MultiLineString", coordinates },
      })),
    },
    lines,
  };
}

/** The outline of the regions from `from` up to `to`, without the borders inside. */
export function outlineOf(lines: Shapes["lines"], from: number, to: number): Feature<MultiLineString> {
  const inside = (region: number) => region !== NOBODY && region >= from && region < to;
  return {
    type: "Feature",
    properties: {},
    geometry: {
      type: "MultiLineString",
      coordinates: lines.filter(({ sides: [a, b] }) => inside(a) !== inside(b)).map((line) => line.points),
    },
  };
}
