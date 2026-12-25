import { describe, expect, it } from "vitest";
import { hemicycle, path, polygon, ring, scale, treemap, trend } from "./geometry.ts";

describe("scale", () => {
  it("places values and survives an empty range", () => {
    expect(scale(0, 10, 100, 0)(2.5)).toBe(75);
    expect(scale(5, 5, 0, 100)(5)).toBe(50);
  });
});

describe("hemicycle", () => {
  it("gives exactly one seat to each member, whatever the size of the chamber", () => {
    for (const total of [1, 2, 9, 11, 25, 81, 193, 513, 705]) {
      const seats = hemicycle(total, 11, 92, 254);
      expect(seats).toHaveLength(total);
      expect(new Set(seats.map((s) => `${s.x.toFixed(2)},${s.y.toFixed(2)}`)).size, `${total} seats apart`).toBe(total);
    }
    expect(hemicycle(0, 3, 10, 20)).toEqual([]);
  });
  it("reads from left to right and never goes below the floor", () => {
    const seats = hemicycle(513, 11, 92, 254);
    expect(seats[0]!.x).toBeLessThan(0);
    expect(seats.at(-1)!.x).toBeGreaterThan(0);
    expect(Math.max(...seats.map((s) => s.y))).toBeLessThanOrEqual(1e-9);
    expect(seats.map((s) => s.index)).toEqual([...seats.keys()]);
  });
});

describe("ring", () => {
  it("covers the whole circle", () => {
    const arcs = ring([44, 31, 25], 100, 0);
    expect(arcs.map((a) => a.length)).toEqual([44, 31, 25]);
    expect(arcs.at(-1)!.offset + arcs.at(-1)!.length).toBe(100);
  });
  it("draws nothing for nothing, and never a negative slice", () => {
    expect(ring([0, 0], 100, 3)).toEqual([
      { length: 0, offset: 0 },
      { length: 0, offset: 0 },
    ]);
    expect(ring([-5, 10], 100, 0)[0]!.length).toBe(0);
  });
});

describe("treemap", () => {
  it("keeps areas true to the values, inside the frame and without overlaps", () => {
    const values = [51, 22, 13, 7.8, 11, 6.9, 4.1, 0];
    const tiles = treemap(values, 1000, 400);
    expect(tiles).toHaveLength(7);
    const total = values.reduce((a, b) => a + b, 0);
    for (const t of tiles) {
      expect(t.width * t.height).toBeCloseTo((values[t.index]! / total) * 400_000, 3);
      expect(t.x + t.width).toBeLessThanOrEqual(1000.001);
      expect(t.y + t.height).toBeLessThanOrEqual(400.001);
    }
    for (const [i, a] of tiles.entries())
      for (const b of tiles.slice(i + 1)) {
        const overlap =
          Math.min(a.x + a.width, b.x + b.width) - Math.max(a.x, b.x) > 0.001 &&
          Math.min(a.y + a.height, b.y + b.height) - Math.max(a.y, b.y) > 0.001;
        expect(overlap).toBe(false);
      }
    expect(treemap([], 10, 10)).toEqual([]);
  });
});

describe("others", () => {
  it("polygon starts at the top and stays inside its limit", () => {
    const [top] = polygon([200, 50, 50], 100, 10);
    expect([top!.x, top!.y]).toEqual([0, -10]);
  });
  it("trend finds a perfect line and admits when there is none", () => {
    expect(
      trend([
        { x: 0, y: 1 },
        { x: 1, y: 3 },
        { x: 2, y: 5 },
      ]),
    ).toEqual({ slope: 2, start: 1, strength: 1 });
    expect(
      trend([
        { x: 1, y: 1 },
        { x: 1, y: 2 },
      ]).strength,
    ).toBe(0);
  });
  it("path writes nothing for no points", () =>
    expect([
      path([]),
      path(
        [
          { x: 1, y: 2.04 },
          { x: 3, y: 4 },
        ],
        true,
      ),
    ]).toEqual(["", "M1 2L3 4Z"]));
});
