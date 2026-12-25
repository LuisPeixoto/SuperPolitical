import { describe, expect, it } from "vitest";
import { cutsOf, face, faceKey, facePicture, type Face } from "./face.ts";

const ana: Face = { looks: [2, 1, 1, 50, 50, 1, 0, 0, 1, 2], female: true, age: 24, seed: 7 };

describe("faces", () => {
  it("are the same for the same person and another for somebody else", () => {
    expect(face(ana)).toBe(face({ ...ana }));
    expect(face({ ...ana, seed: 8 })).not.toBe(face(ana));
  });
  it("grow old", () => expect(face({ ...ana, age: 70 })).not.toBe(face(ana)));
  it("are whole pictures with every cut, at any age, without a number that went wrong", () => {
    for (const female of [true, false])
      for (const cut of cutsOf(female).keys())
        for (const age of [0, 17, 45, 110])
          for (const wide of [0, 100]) {
            const svg = face({ looks: [cut, cut, cut, wide, wide, cut, 1, cut, 1, cut], female, age, seed: cut * 977 });
            expect(svg.startsWith("<svg") && svg.endsWith("</svg>")).toBe(true);
            expect(svg).not.toMatch(/NaN|undefined|Infinity/);
          }
  });
  it("draw something even with numbers out of the lists, because a game file can bring any", () => {
    for (const looks of [[], [99, 99, 99, 9999, -5, 99, 99, 99, 99, 99], [NaN]])
      expect(face({ ...ana, looks })).not.toMatch(/undefined|<script/);
  });
  it("travel by name, and the name of a picture file is not one of them", () => {
    expect(facePicture(faceKey(ana), 64)).toMatch(/^data:image\/svg\+xml,/);
    expect(facePicture("marina", 64)).toBeUndefined();
  });
});
