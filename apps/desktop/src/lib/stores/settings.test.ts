import { describe, expect, it, vi } from "vitest";
import type { Backend } from "../backend.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { defaults, parse, Settings } from "./settings.svelte.ts";

const fake = (changes: Partial<Backend>): Backend => ({
  loadSettings: async () => null,
  saveSettings: async () => {},
  fullscreen: async () => {},
  selfCheckWanted: async () => 0,
  finishSelfCheck: async () => {},
  rewrite: async () => null,
  print: async () => {},
  music: async () => null,
  ...changes,
});

describe("settings", () => {
  it("start with the defaults when nothing was saved", () => expect(parse(null)).toEqual(defaults));
  it("ignore values that make no sense, one by one", () => {
    expect(parse('{"language":"xx","palette":"safe","textSize":900,"reduceMotion":"yes"}')).toEqual({
      ...defaults,
      palette: "safe",
      textSize: 130,
    });
    expect(parse('{"textSize":"big"}')).toEqual(defaults);
    expect(parse('{"textSize":103}').textSize).toBe(105);
    expect([parse('{"music":false}').music, parse('{"music":"no"}').music]).toEqual([false, true]);
  });
  it("keep the size of the window only when the system accepts it", async () => {
    const saved: string[] = [];
    const no = new Settings(fake({ fullscreen: () => Promise.reject(new Error("no")) }));
    expect([await no.fullscreen(false), no.choices.fullscreen]).toEqual([false, true]);
    const yes = new Settings(fake({ saveSettings: async (text) => void saved.push(text) }));
    expect([await yes.fullscreen(false), yes.choices.fullscreen]).toEqual([true, false]);
    expect(parse(saved.at(-1)!).fullscreen).toBe(false);
  });
  it("keep how time runs, and fill what an older file did not have", () => {
    expect(parse('{"advanceBy":"month","stops":{"deaths":true,"mine":"no","war":true},"stopsHere":false}')).toEqual({
      ...defaults,
      advanceBy: "month",
      stops: { ...defaults.stops, deaths: true },
      stopsHere: false,
    });
    expect(parse('{"advanceBy":"century","stops":7}')).toEqual(defaults);
  });
  it("say so when the file is damaged, and go on with the defaults", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    const settings = new Settings(fake({ loadSettings: async () => "{" }));
    await settings.load();
    expect([settings.problem, settings.choices]).toEqual(["load", defaults]);
  });
  it("change the language at once and keep the last choice, even when an earlier save is slow", async () => {
    const saved: string[] = [];
    let wait = 20;
    const settings = new Settings(
      fake({
        saveSettings: async (text) => {
          await new Promise((r) => setTimeout(r, wait));
          wait = 0;
          saved.push(text);
        },
      }),
    );
    void settings.change({ language: "en" });
    expect(i18n.language).toBe("en");
    await settings.change({ language: "pt-BR", textSize: 110 });
    expect(saved.map((text) => JSON.parse(text).language)).toEqual(["en", "pt-BR"]);
    expect(settings.problem).toBeNull();
  });
  it("report a save that failed and clear the report when one works", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    let broken = true;
    const settings = new Settings(
      fake({
        saveSettings: async () => {
          if (broken) throw new Error("disk full");
        },
      }),
    );
    await settings.change({ textSize: 110 });
    expect(settings.problem).toBe("save");
    broken = false;
    await settings.change({ textSize: 115 });
    expect(settings.problem).toBeNull();
  });
});
