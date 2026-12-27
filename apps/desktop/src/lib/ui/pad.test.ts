import { describe, expect, it } from "vitest";
import { nearest, type Box } from "./pad.svelte.ts";

const at = (x: number, y: number): Box => ({ x, y, w: 10, h: 10 });
describe("a controller", () => {
  const from = at(100, 100);
  const all = [at(100, 40), at(100, 160), at(40, 100), at(160, 100), at(400, 130)];
  it("goes to what is in that direction", () => {
    expect([
      nearest(from, all, "up"),
      nearest(from, all, "down"),
      nearest(from, all, "left"),
      nearest(from, all, "right"),
    ]).toEqual([0, 1, 2, 3]);
  });
  it("stays when there is nothing there", () => {
    expect(nearest(at(0, 0), all, "up")).toBe(-1);
  });
  it("prefers what is in line to what is only near", () => {
    expect(nearest(from, [at(150, 120), at(100, 200)], "down")).toBe(1);
  });
});
