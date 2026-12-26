import { tracks, type Track } from "./tracks.ts";

/** The little that the player asks from the sound of the browser, so that a test can count what it does. */
export type Sound = Pick<AudioContext, "currentTime" | "destination" | "state"> & {
  createGain(): GainNode;
  createBufferSource(): AudioBufferSourceNode;
  decodeAudioData(bytes: ArrayBuffer): Promise<AudioBuffer>;
  resume(): Promise<void>;
  suspend(): Promise<void>;
  close(): Promise<void>;
};

const FADE = 2.5;
/** Seconds of silence before a track that does not loop comes back. */
const REST = 45;
const LOUD = 0.55;
/** These are heard once, and then the world goes on. */
const ONCE = new Set(["09", "10"]);
const WORLD = "02";

interface Playing {
  name: string;
  gain: GainNode;
  source: AudioBufferSourceNode;
}

/**
 * Plays one track at a time. Another one comes in with a fade, the same one is never started again, and a problem with the sound is only silence:
 * nothing here ever stops the game.
 */
export class Player {
  #sound?: Sound;
  #on = false;
  #hidden = false;
  #wanted: string | null = null;
  #now?: Playing;
  /** Counts the changes, so that a file that arrives late does not play over what was asked after it. */
  #turn = 0;
  #rest?: ReturnType<typeof setTimeout>;
  /** The files that could not be read. They are not asked for again. */
  readonly #broken = new Set<string>();
  onmissing?: () => void;

  constructor(
    private readonly load: (file: string) => Promise<ArrayBuffer | null>,
    private readonly open: () => Sound = () => new AudioContext(),
  ) {}

  get playing(): string | null {
    return this.#now?.name ?? null;
  }

  /** The switch of the settings. Off, there is no sound and nothing is loaded. */
  turn(on: boolean): void {
    if (on === this.#on) return;
    this.#on = on;
    if (on) return void this.#change();
    this.#stop(0.3);
    const sound = this.#sound;
    this.#sound = undefined;
    // What is fading has a moment to end.
    if (sound) setTimeout(() => void sound.close().catch(() => {}), 400);
  }

  /** The track of the screen that opened. Null keeps the one that is playing. */
  want(name: string | null): void {
    if (name === null || name === this.#wanted) return;
    this.#wanted = name;
    void this.#change();
  }

  /** A window that nobody sees makes no sound. */
  hide(hidden: boolean): void {
    this.#hidden = hidden;
    if (!this.#sound) return;
    void (hidden ? this.#sound.suspend() : this.#sound.resume()).catch(() => {});
  }

  /** Some systems only allow sound after the first click or key. */
  wake(): void {
    if (this.#on && !this.#hidden && this.#sound?.state === "suspended") void this.#sound.resume().catch(() => {});
  }

  async #change(): Promise<void> {
    const name = this.#wanted;
    if (!this.#on || name === null || this.#now?.name === name) return;
    const track = tracks[name];
    const turn = ++this.#turn;
    clearTimeout(this.#rest);
    if (!track || this.#broken.has(name)) return this.#stop(FADE);
    try {
      const bytes = await this.load(track.file);
      if (turn !== this.#turn || !this.#on) return;
      if (!bytes) throw new Error(`${track.file} is not here`);
      // The sound of the system can take long to open, so it is only touched when there is something to play.
      this.#sound ??= this.open();
      if (this.#hidden) void this.#sound.suspend().catch(() => {});
      const buffer = await this.#sound.decodeAudioData(bytes);
      if (turn !== this.#turn || !this.#on || !this.#sound) return;
      this.#stop(FADE);
      this.#start(this.#sound, name, track, buffer);
    } catch (error) {
      console.warn("music", error);
      this.#broken.add(name);
      if (turn === this.#turn) this.#stop(FADE);
      this.onmissing?.();
    }
  }

  #start(sound: Sound, name: string, track: Track, buffer: AudioBuffer): void {
    const [source, gain] = [sound.createBufferSource(), sound.createGain()];
    source.buffer = buffer;
    if (track.loop) {
      source.loop = true;
      // Both points are in what repeats, so the sound after one is the sound after the other.
      [source.loopStart, source.loopEnd] = [track.lead, track.lead + track.seconds];
    }
    source.connect(gain);
    gain.connect(sound.destination);
    gain.gain.setValueAtTime(0, sound.currentTime);
    gain.gain.linearRampToValueAtTime(LOUD, sound.currentTime + FADE);
    source.start(0, track.lead);
    const playing = { name, gain, source };
    this.#now = playing;
    source.onended = () => {
      if (this.#now !== playing) return;
      this.#now = undefined;
      if (ONCE.has(name)) {
        this.#wanted = WORLD;
        void this.#change();
      } else this.#rest = setTimeout(() => void this.#change(), REST * 1000);
    };
  }

  #stop(fade: number): void {
    clearTimeout(this.#rest);
    const now = this.#now;
    this.#now = undefined;
    if (!now || !this.#sound) return;
    const time = this.#sound.currentTime;
    now.gain.gain.cancelScheduledValues(time);
    now.gain.gain.setValueAtTime(now.gain.gain.value, time);
    now.gain.gain.linearRampToValueAtTime(0, time + fade);
    now.source.stop(time + fade);
  }
}
