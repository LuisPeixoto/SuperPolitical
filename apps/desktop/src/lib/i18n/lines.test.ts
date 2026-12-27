import { describe, expect, it } from "vitest";
import { circleEn } from "./circle.en.ts";
import { circlePtBR } from "./circle.pt-BR.ts";

describe("lines with no way back", () => {
  it("have a name in every language, whoever wrote the scene that crosses them", () => {
    const files = import.meta.glob<object[]>("../../../../../data/story/**/*.json", { import: "default", eager: true });
    const text = JSON.stringify(Object.values(files));
    const crossed = new Set([...text.matchAll(/"(?:line|cross)":"([\w-]+)"/g)].map((found) => found[1]!));
    expect(crossed.size).toBeGreaterThan(15);
    for (const names of [circlePtBR.account.names, circleEn.account.names])
      for (const line of crossed) expect(Object.keys(names), line).toContain(line);
  });
});
