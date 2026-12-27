import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import type { Wish } from "./expansion.ts";
import type { Answers, Asked, Pulse, Questions } from "./types.ts";

/** The version of the questions this interface knows. The engine says its own, and both must be the same. */
export const CONTRACT = 10;

// Unit tests have no window at all.
const framed = typeof window !== "undefined" && window.top !== window;
/** A frame opened by the self check asks through the window it is in. */
const shell = framed
  ? (window.top as unknown as { __TAURI_INTERNALS__?: { invoke: typeof invoke } }).__TAURI_INTERNALS__
  : undefined;
const inside = framed ? shell !== undefined : isTauri();
const call: typeof invoke = shell ? (command, given) => shell.invoke(command, given) : invoke;
const text = new TextDecoder();

/** What the engine said when it could not answer, in words for the player. */
export class EngineError extends Error {}

/** What a frame of the self check still waits for, so that a screen that never opens can say why. */
const asking = new Map<number, string>();
let asked = 0;

async function bytes(name: string, question: unknown): Promise<ArrayBuffer> {
  if (inside) {
    const number = (asked += 1);
    if (framed) document.documentElement.dataset.asking = [...asking.set(number, name).values()].join(" ");
    try {
      return await call<ArrayBuffer>("engine", { name, arguments: question });
    } catch (error) {
      throw new EngineError(typeof error === "string" ? error : String(error));
    } finally {
      asking.delete(number);
      if (framed) document.documentElement.dataset.asking = [...asking.values()].join(" ");
    }
  }
  // In a browser, during development and tests, `crates/sp-server/examples/serve.rs` answers.
  const answer = await fetch(`/engine/${name}`, {
    method: "POST",
    headers: { "x-superpolitical": "1" },
    body: JSON.stringify(question),
  });
  if (answer.status === 400) throw new EngineError(await answer.text());
  if (!answer.ok) throw new EngineError(`${answer.status}`);
  return answer.arrayBuffer();
}

export async function ask<Name extends Asked>(name: Name, question: Questions[Name]): Promise<Answers[Name]> {
  return JSON.parse(text.decode(await bytes(name, question))) as Answers[Name];
}

/** Something about shared worlds, which belongs to the shell and not to the engine: the world can be in another computer. */
export async function wish<T>(asked: Wish): Promise<T> {
  if (inside) {
    try {
      return await call<T>("worlds", { wish: asked });
    } catch (error) {
      throw new EngineError(typeof error === "string" ? error : String(error));
    }
  }
  const answer = await fetch("/worlds", {
    method: "POST",
    headers: { "x-superpolitical": "1" },
    body: JSON.stringify(asked),
  });
  if (!answer.ok) throw new EngineError((await answer.text()) || `${answer.status}`);
  return (await answer.json()) as T;
}

/** What is long comes as numbers, ready to be drawn. */
export const askNumbers = (name: "map" | "places" | "layer", question: object = {}): Promise<ArrayBuffer> =>
  bytes(name, question);

/** Hears about the days as they pass. */
export function watch(heard: (pulse: Pulse) => void): void {
  if (inside && !framed) {
    void invoke("watch", { channel: new Channel<Pulse>(heard) });
    return;
  }
  let last = "";
  const beat = async () => {
    try {
      const pulse = await ask("pulse", {});
      const now = JSON.stringify(pulse);
      if (now !== last) heard(pulse);
      last = now;
    } catch {
      // The engine of the tests can be late or gone. The next beat asks again.
    }
    setTimeout(beat, 150);
  };
  void beat();
}

/** Whether there is an engine to ask. The gallery works without one. */
export async function present(): Promise<boolean> {
  try {
    return (await ask("contract", {})) === CONTRACT;
  } catch {
    return false;
  }
}
