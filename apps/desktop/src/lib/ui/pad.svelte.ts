/** A game controller walks the screen as the keyboard does: to the nearest thing in that direction. */
export interface Box {
  x: number;
  y: number;
  w: number;
  h: number;
}
export type Way = "up" | "down" | "left" | "right";

/** Which box is the next one in a direction. What is in line counts more than what is only near. */
export function nearest(from: Box, all: readonly Box[], way: Way): number {
  const middle = (box: Box): [number, number] => [box.x + box.w / 2, box.y + box.h / 2];
  const [x, y] = middle(from);
  let [best, least] = [-1, Infinity];
  all.forEach((box, at) => {
    const [bx, by] = middle(box);
    const [ahead, aside] =
      way === "up"
        ? [y - by, bx - x]
        : way === "down"
          ? [by - y, bx - x]
          : way === "left"
            ? [x - bx, by - y]
            : [bx - x, by - y];
    if (ahead <= 2) return;
    const cost = ahead + Math.abs(aside) * 2.2;
    if (cost < least) [best, least] = [at, cost];
  });
  return best;
}

const BUTTONS: Record<number, Way> = { 12: "up", 13: "down", 14: "left", 15: "right" };
const WAIT = 170;

class Pad {
  found = $state(false);
  #held = new Map<string, number>();
  #beat = 0;

  /** `onday` passes a day. The answer stops everything. */
  start(onday: () => void): () => void {
    const look = () => {
      this.#beat = requestAnimationFrame(look);
      const pad = navigator.getGamepads?.().find((one) => one?.connected);
      if (!pad) return void (this.found &&= false);
      this.found ||= true;
      const pressed = (at: number) => pad.buttons[at]?.pressed ?? false;
      const [side = 0, down = 0] = pad.axes;
      for (const [at, way] of Object.entries(BUTTONS))
        this.#hold(way, pressed(Number(at)) || stick(way, side, down), () => walk(way));
      this.#hold("a", pressed(0), () => (document.activeElement as HTMLElement | null)?.click(), false);
      this.#hold("b", pressed(1), () => leave(), false);
      this.#hold("start", pressed(9), onday, false);
      document
        .querySelector("[data-scroll], main")
        ?.scrollBy(0, Math.abs(pad.axes[3] ?? 0) > 0.25 ? pad.axes[3]! * 18 : 0);
    };
    const begin = () => {
      cancelAnimationFrame(this.#beat);
      look();
    };
    addEventListener("gamepadconnected", begin);
    if (navigator.getGamepads?.().some(Boolean)) begin();
    return () => {
      cancelAnimationFrame(this.#beat);
      removeEventListener("gamepadconnected", begin);
    };
  }

  /** Held, a direction repeats. A button counts once. */
  #hold(name: string, down: boolean, work: () => void, repeats = true): void {
    const [now, last] = [performance.now(), this.#held.get(name)];
    if (!down) return void this.#held.delete(name);
    if (last !== undefined && (!repeats || now - last < WAIT)) return;
    this.#held.set(name, now);
    work();
  }
}

const stick = (way: Way, side: number, down: number) =>
  way === "up" ? down < -0.55 : way === "down" ? down > 0.55 : way === "left" ? side < -0.55 : side > 0.55;

function leave(): void {
  const open = document.querySelector("dialog[open]");
  if (open) open.dispatchEvent(new Event("cancel", { cancelable: true }));
  else history.back();
}

function walk(way: Way): void {
  const root = document.querySelector("dialog[open]") ?? document.body;
  const all = [
    ...root.querySelectorAll<HTMLElement>(
      "a[href], button:not(:disabled), input:not(:disabled), select, [tabindex='0']",
    ),
  ].filter((one) => one.checkVisibility() && one.getBoundingClientRect().width > 0);
  const now = document.activeElement as HTMLElement | null;
  if (!now || now === document.body) return all[0]?.focus();
  const box = (one: Element): Box => {
    const { x, y, width: w, height: h } = one.getBoundingClientRect();
    return { x, y, w, h };
  };
  const others = all.filter((one) => one !== now);
  const next = others[nearest(box(now), others.map(box), way)];
  next?.focus({ focusVisible: true } as FocusOptions);
  next?.scrollIntoView({ block: "nearest", inline: "nearest" });
}

export const pad = new Pad();
