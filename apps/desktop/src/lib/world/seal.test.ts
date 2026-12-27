import { beforeEach, describe, expect, it, vi } from "vitest";
import { codeOf, pairOf, seal, unseal } from "./seal.ts";

describe("notes between two people", () => {
  beforeEach(() => {
    const kept = new Map<string, string>();
    vi.stubGlobal("localStorage", {
      getItem: (name: string) => kept.get(name) ?? null,
      setItem: (name: string, text: string) => void kept.set(name, text),
    });
  });

  it("are read by both and by nobody else", async () => {
    const [ana, bia, caio] = [await pairOf("a"), await pairOf("b"), await pairOf("c")];
    const note = await seal(ana, bia.open, "Eu ofereço a Defesa.");
    expect(note).toMatch(/^[A-Za-z0-9+/=.]+$/);
    expect(await unseal(bia, ana.open, note)).toBe("Eu ofereço a Defesa.");
    expect(await unseal(ana, bia.open, note)).toBe("Eu ofereço a Defesa.");
    expect(await unseal(caio, ana.open, note)).toBeNull();
    expect(await unseal(bia, ana.open, note.slice(0, -6) + "AAAA==")).toBeNull();
    expect(await unseal(bia, ana.open, "nothing")).toBeNull();
  });

  it("use the same keys the next time, and a code that both see", async () => {
    const [first, again, other] = [await pairOf("a"), await pairOf("a"), await pairOf("b")];
    expect(again.open).toBe(first.open);
    expect(await codeOf(first.open, other.open)).toBe(await codeOf(other.open, first.open));
    expect(await codeOf(first.open, other.open)).toMatch(/^\d{4} \d{4} \d{4}$/);
  });

  it("fit in what the server accepts", async () => {
    const [ana, bia] = [await pairOf("a"), await pairOf("b")];
    expect((await seal(ana, bia.open, "ç".repeat(280))).length).toBeLessThan(1800);
    expect(ana.open.length).toBeLessThan(200);
  });
});
