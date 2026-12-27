import { describe, expect, it } from "vitest";
import { placePicture, places } from "./place.ts";

describe("places", () => {
  it("are whole pictures at every hour, and each one is another", () => {
    const all = places.flatMap((set) => [0, 1, 2].map((hour) => decodeURIComponent(placePicture(set, hour))));
    for (const svg of all) {
      expect(svg.includes("<svg") && svg.endsWith("</svg>")).toBe(true);
      expect(svg).not.toMatch(/NaN|undefined|Infinity/);
    }
    expect(new Set(all).size).toBeGreaterThan(places.length * 2.5);
  });
  it("exist for every scene that was written", () => {
    const files = import.meta.glob<{ set: string }[]>("../../../../../data/story/*.json", {
      import: "default",
      eager: true,
    });
    const sets = Object.values(files).flatMap((scenes) => scenes.map((scene) => scene.set));
    expect(sets.length).toBeGreaterThan(50);
    for (const set of new Set(sets)) expect(places).toContain(set);
  });
});
