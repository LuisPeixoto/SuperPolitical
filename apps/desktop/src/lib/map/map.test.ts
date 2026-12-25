import { describe, expect, it } from "vitest";
import { limits, step } from "./layers.ts";
import { group, nearest, readPlaces } from "./places.ts";
import { area, contains, outlineOf, readShapes } from "./shapes.ts";

const square = (x: number, y: number, size: number): [number, number][] => [
  [x, y],
  [x, y + size],
  [x + size, y + size],
  [x + size, y],
];

describe("shapes", () => {
  it("know land from holes and what is inside", () => {
    expect(area(square(0, 0, 10))).toBeLessThan(0);
    expect(area(square(0, 0, 10).reverse())).toBeGreaterThan(0);
    expect(contains(square(0, 0, 10), [5, 5])).toBe(true);
    expect(contains(square(0, 0, 10), [15, 5])).toBe(false);
  });
  it("are read from the numbers of the engine, with each hole in its land", () => {
    const land = square(0, 0, 10e5).flat();
    const hole = square(2e5, 2e5, 1e5).reverse().flat();
    const numbers = [2, 16, 1, 4, 4, 4, 7, 7, 2, 0, 7, 0xffffffff, ...land, ...hole, 0, 0, 10e5, 0];
    const { regions, lines } = readShapes(Int32Array.from(numbers).buffer);
    expect(regions.features).toHaveLength(1);
    expect(regions.features[0]!.id).toBe(7);
    expect(regions.features[0]!.geometry.coordinates[0]).toHaveLength(2);
    expect(outlineOf(lines, 7, 8).geometry.coordinates).toEqual([
      [
        [0, 0],
        [10, 0],
      ],
    ]);
    expect(outlineOf(lines, 1, 7).geometry.coordinates).toEqual([]);
  });
});

describe("places", () => {
  const columns = [[3], [0, 100e5, 0.5e5], [0, 10e5, 0.5e5], [5_000_000, 100, 60_000], [11, 12, 13]].flat();
  const places = readPlaces(Int32Array.from(columns).buffer);
  it("are grouped by size and area without losing any", () => {
    const { order, cells } = group(places);
    expect([...order].sort()).toEqual([0, 1, 2]);
    expect(cells.reduce((sum, cell) => sum + cell.count, 0)).toBe(3);
    expect(cells[0]!.tier).toBe(0);
  });
  it("answer to the pointer only when they are in sight", () => {
    expect(nearest(places, 0.4, 0.4, 1, 9)).toBe(2);
    expect(nearest(places, 0.4, 0.4, 1, 1)).toBe(0);
    expect(nearest(places, 50, 50, 1, 9)).toBeUndefined();
  });
});

describe("layers", () => {
  it("put about the same number of territories in each step, and leave out who has no value", () => {
    const between = limits(Float32Array.from([-1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]));
    expect(between).toHaveLength(4);
    const counts = [0, 0, 0, 0, 0, 0];
    for (let value = 1; value <= 10; value++) counts[step(value, between)]! += 1;
    expect(counts).toEqual([0, 2, 2, 2, 2, 2]);
    expect(step(-1, between)).toBe(0);
    expect(limits(Float32Array.from([-1]))).toEqual([]);
  });
});
