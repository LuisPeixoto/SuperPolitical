import { describe, expect, it } from "vitest";
import type { CompanyInfo } from "../engine/types.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { axis, changeOf, changeTone, companyName, digits, valueOf } from "./economy.ts";

describe("numbers of the economy", () => {
  it("hold every value between round marks", () => {
    for (const values of [
      [3.1, 4.7],
      [0, 0],
      [-2.2, 9.6],
      [81_000, 120_000],
      [0.51, 0.52],
    ]) {
      const { min, max, ticks } = axis(values);
      expect(min).toBeLessThanOrEqual(Math.min(...values));
      expect(max).toBeGreaterThanOrEqual(Math.max(...values));
      expect(ticks.length).toBeGreaterThan(2);
      expect(ticks.length).toBeLessThan(8);
      const texts = ticks.map((tick) => tick.toFixed(digits(ticks)));
      expect(new Set(texts).size).toBe(texts.length);
    }
  });
  it("are written in the money of the country and in the language of the player", () => {
    i18n.language = "pt-BR";
    expect(valueOf("each", 62_700, "BRL")).toBe("R$\u00a062.700");
    expect(valueOf("inflation", 5.02, "BRL")).toBe("5,0%");
    expect(valueOf("inequality", 50.3, "BRL")).toBe("0,50");
    expect(changeOf("inflation", { value: 5, change: -0.42, trend: [] })).toBe("−0,4");
    i18n.language = "en";
    expect(valueOf("each", 90_026, "USD")).toBe("US$\u00a090,026");
    i18n.language = "pt-BR";
  });
  it("say when a change is bad", () => {
    expect([changeTone("inflation", 2), changeTone("each", 2), changeTone("idle", -1), changeTone("debt", 0)]).toEqual([
      "critical",
      "positive",
      "positive",
      "muted",
    ]);
  });
  it("name every kind of company in both languages", () => {
    const company = { family: "Assis", sector: 6, place: { name: "Recife" } } as CompanyInfo;
    for (const language of ["pt-BR", "en"] as const) {
      i18n.language = language;
      const names = i18n.m.lists.companies.map((_, style) => companyName({ ...company, style }));
      expect(new Set(names).size).toBe(6);
      expect(names.join()).not.toMatch(/[{}]/);
    }
    i18n.language = "pt-BR";
  });
});
