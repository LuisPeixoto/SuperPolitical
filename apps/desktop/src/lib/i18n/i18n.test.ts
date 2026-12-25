import { describe, expect, it } from "vitest";
import { Format } from "./format.ts";
import { fill, i18n } from "./index.svelte.ts";
import { en } from "./messages.en.ts";
import { ptBR } from "./messages.pt-BR.ts";

const leaves = (node: object, path = ""): [string, string][] =>
  Object.entries(node).flatMap(([key, value]) =>
    typeof value === "string" ? [[path + key, value]] : leaves(value, `${path}${key}.`),
  );
const places = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();

describe("catalogues", () => {
  it("have the same keys and the same places to fill", () => {
    const other = new Map(leaves(en));
    expect([...other.keys()].sort()).toEqual(
      leaves(ptBR)
        .map(([key]) => key)
        .sort(),
    );
    for (const [key, text] of leaves(ptBR)) expect(places(other.get(key)!), key).toEqual(places(text));
  });
  it("leave no sentence empty", () => {
    for (const [key, text] of [...leaves(ptBR), ...leaves(en)]) expect(text.trim(), key).not.toBe("");
  });
  it("fill the places and keep a forgotten one visible", () => {
    expect(fill("{a} de {b}", { a: 3 })).toBe("3 de {b}");
  });
  it("can be stretched to test the layout", () => {
    i18n.stretched = true;
    expect(i18n.m.settings.title.length).toBeGreaterThanOrEqual(Math.floor(ptBR.settings.title.length * 1.4));
    i18n.stretched = false;
    expect(i18n.m.settings.title).toBe(ptBR.settings.title);
  });
});

describe("formats", () => {
  const [pt, us] = [new Format("pt-BR"), new Format("en")];
  it("write numbers as each language does", () => {
    expect(pt.number(1234567.891, 1)).toBe("1.234.567,9");
    expect(us.number(1234567.891, 1)).toBe("1,234,567.9");
    expect(pt.compact(412_000).replace(/\s/g, " ")).toBe("412 mil");
    expect(pt.percent(4.2, 1)).toBe("4,2%");
  });
  it("show the direction of a change with a real minus, and none for zero", () => {
    expect([2.1, -0.4, 0, -0.04].map((v) => pt.signed(v))).toEqual(["+2,1", "−0,4", "0,0", "0,0"]);
  });
  it("write money with the symbol of the currency", () => {
    expect(pt.money(1780, "BRL").replace(/\s/g, " ")).toBe("R$ 1.780");
    expect(pt.money(-21e9, "BRL").replace(/\s/g, " ")).toBe("−R$ 21 bi");
    expect(us.money(81, "USD").replace(/\s/g, " ")).toBe("US$ 81");
  });
  it("write dates that do not depend on the computer's time zone", () => {
    const day = new Date(Date.UTC(2026, 2, 15));
    expect(pt.date(day)).toBe("15 março 2026");
    expect(us.date(day)).toBe("15 March 2026");
    expect([pt.weekday(day), pt.weekday(new Date(Date.UTC(2026, 2, 16)))]).toEqual(["Domingo", "Segunda"]);
  });
  it("choose the plural form", () => {
    expect([1, 2, 1500].map((n) => pt.plural(ptBR.ui.rows, n))).toEqual(["1 linha", "2 linhas", "1.500 linhas"]);
  });
});
