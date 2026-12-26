import { describe, expect, it, vi } from "vitest";
import { views } from "../views/list.ts";
import { Player, type Sound } from "./player.ts";
import { trackOf, tracks } from "./tracks.ts";

/** A sound card that only writes down what it was told. */
function fake() {
  const started: { loop: boolean; from: number; to: number; ended?: () => void }[] = [];
  const param = { value: 0, setValueAtTime: vi.fn(), linearRampToValueAtTime: vi.fn(), cancelScheduledValues: vi.fn() };
  const sound = {
    currentTime: 0,
    state: "running",
    destination: {},
    createGain: () => ({ gain: param, connect: vi.fn() }),
    createBufferSource: () => {
      const source = {
        loop: false,
        loopStart: 0,
        loopEnd: 0,
        connect: vi.fn(),
        stop: vi.fn(),
        onended: undefined as undefined | (() => void),
        start: () =>
          started.push({
            loop: source.loop,
            from: source.loopStart,
            to: source.loopEnd,
            ended: () => source.onended?.(),
          }),
      };
      return source;
    },
    decodeAudioData: async () => ({}),
    resume: vi.fn(async () => {}),
    suspend: vi.fn(async () => {}),
    close: vi.fn(async () => {}),
  };
  return { sound: sound as unknown as Sound, spies: sound, started };
}
const settle = () => new Promise((done) => setTimeout(done));

describe("music", () => {
  it("knows what to do in every screen", () => {
    const areas = new Set(views.map((view) => view.route.split("/")[1] ?? ""));
    expect([...areas].filter((area) => trackOf(area) === undefined)).toEqual([]);
    expect(Object.keys(tracks)).toHaveLength(10);
  });

  it("does not start again in a screen with the same track, and changes in another one", async () => {
    const { sound, started } = fake();
    const load = vi.fn(async () => new ArrayBuffer(1));
    const player = new Player(load, () => sound);
    player.turn(true);
    player.want(trackOf("world")!);
    await settle();
    player.want(trackOf("economy")!);
    player.want(trackOf("settings")!);
    await settle();
    expect(started).toHaveLength(1);
    expect(started[0]).toMatchObject({ loop: true, from: 1, to: 1 + tracks["02"]!.seconds });
    player.want(trackOf("crisis")!);
    await settle();
    expect([started.length, player.playing]).toEqual([2, "07"]);
  });

  it("loads nothing when it is off", async () => {
    const { sound, spies } = fake();
    const load = vi.fn(async () => new ArrayBuffer(1));
    const open = vi.fn(() => sound);
    const player = new Player(load, open);
    player.want("02");
    await settle();
    expect([load.mock.calls.length, open.mock.calls.length]).toEqual([0, 0]);
    player.turn(true);
    await settle();
    expect(load).toHaveBeenCalledTimes(1);
    player.turn(false);
    player.want("04");
    await new Promise((done) => setTimeout(done, 450));
    expect([load.mock.calls.length, spies.close.mock.calls.length, player.playing]).toEqual([1, 1, null]);
  });

  it("plays the last one that was asked for, even when files arrive late", async () => {
    const { sound, started } = fake();
    const waiting: ((bytes: ArrayBuffer) => void)[] = [];
    const player = new Player(
      () => new Promise((done) => waiting.push(done)),
      () => sound,
    );
    player.turn(true);
    player.want("02");
    player.want("05");
    waiting[1]!(new ArrayBuffer(1));
    await settle();
    waiting[0]!(new ArrayBuffer(1));
    await settle();
    expect([started.length, player.playing]).toEqual([1, "05"]);
  });

  it("gives way to the world after what is heard once", async () => {
    const { sound, started } = fake();
    const player = new Player(
      async () => new ArrayBuffer(1),
      () => sound,
    );
    player.turn(true);
    player.want("09");
    await settle();
    started[0]!.ended!();
    await settle();
    expect(player.playing).toBe("02");
  });

  it("goes on in silence without the files or without sound", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const missing = vi.fn();
    const open = vi.fn(() => fake().sound);
    const player = new Player(async () => null, open);
    player.onmissing = missing;
    player.turn(true);
    player.want("02");
    await settle();
    expect([player.playing, missing.mock.calls.length, open.mock.calls.length]).toEqual([null, 1, 0]);
    const deaf = new Player(
      async () => new ArrayBuffer(1),
      () => {
        throw new Error("no device");
      },
    );
    deaf.turn(true);
    deaf.want("02");
    await settle();
    expect(deaf.playing).toBeNull();
  });

  it("stops while nobody sees the window", async () => {
    const { sound, spies } = fake();
    const player = new Player(
      async () => new ArrayBuffer(1),
      () => sound,
    );
    player.turn(true);
    player.want("02");
    await settle();
    player.hide(true);
    player.hide(false);
    expect([spies.suspend.mock.calls.length, spies.resume.mock.calls.length]).toEqual([1, 1]);
  });
});
