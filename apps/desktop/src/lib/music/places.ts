/** The sound of where the player is, made here and not recorded: people on a street, a murmur in a plenary, a drum in a barracks. */
export type PlaceSound = "street" | "plenary" | "barracks" | "silence" | null;

export const placeOf = (area: string): PlaceSound =>
  area === "street"
    ? "street"
    : area === "plenary" || area === "vote" || area === "inside"
      ? "plenary"
      : area === "war" || area === "forces" || area === "conflict"
        ? "barracks"
        : area === "fall"
          ? "silence"
          : null;

/** Noise that is brown, which is how many voices far away sound. */
function noise(sound: AudioContext): AudioBuffer {
  const buffer = sound.createBuffer(1, sound.sampleRate * 4, sound.sampleRate);
  const data = buffer.getChannelData(0);
  let last = 0;
  for (let at = 0; at < data.length; at++) {
    last = (last + 0.02 * (Math.random() * 2 - 1)) / 1.02;
    data[at] = last * 3.4;
  }
  // The end meets the beginning, so that the loop is not heard.
  const fade = Math.floor(sound.sampleRate / 5);
  for (let at = 0; at < fade; at++) {
    const part = at / fade;
    data[data.length - fade + at] = data[data.length - fade + at]! * (1 - part) + data[at]! * part;
  }
  return buffer;
}

const shapes = {
  street: { band: 620, wide: 0.5, loud: 0.05, sway: 0.07 },
  plenary: { band: 380, wide: 0.9, loud: 0.06, sway: 0.16 },
  barracks: { band: 120, wide: 0.7, loud: 0.05, sway: 0.03 },
} as const;

export class Places {
  #sound?: AudioContext;
  #noise?: AudioBuffer;
  #stop?: () => void;
  #now: PlaceSound = null;

  /** Goes to a place, or to nowhere. It never throws: a problem with sound is only silence. */
  go(place: PlaceSound, on: boolean): void {
    const wanted = on && place !== "silence" ? place : null;
    if (wanted === this.#now) return;
    this.#now = wanted;
    this.#stop?.();
    this.#stop = undefined;
    if (!wanted || typeof AudioContext === "undefined") return;
    try {
      this.#play(wanted);
    } catch (why) {
      console.warn("places", why);
    }
  }

  wake(): void {
    if (this.#sound?.state === "suspended" && this.#now) void this.#sound.resume();
  }

  hide(hidden: boolean): void {
    if (this.#sound) void (hidden ? this.#sound.suspend() : this.#sound.resume());
  }

  #play(place: Exclude<PlaceSound, "silence" | null>): void {
    const sound = (this.#sound ??= new AudioContext());
    this.#noise ??= noise(sound);
    const shape = shapes[place];
    const [source, band, sway, depth, gain] = [
      sound.createBufferSource(),
      sound.createBiquadFilter(),
      sound.createOscillator(),
      sound.createGain(),
      sound.createGain(),
    ];
    [source.buffer, source.loop] = [this.#noise, true];
    [band.type, band.frequency.value, band.Q.value] = ["bandpass", shape.band, shape.wide];
    [sway.frequency.value, depth.gain.value] = [shape.sway, shape.loud / 2];
    gain.gain.setValueAtTime(0.0001, sound.currentTime);
    gain.gain.linearRampToValueAtTime(shape.loud, sound.currentTime + 1.6);
    source.connect(band).connect(gain).connect(sound.destination);
    sway.connect(depth).connect(gain.gain);
    source.start();
    sway.start();
    const beat = place === "barracks" ? setInterval(() => this.#drum(sound), 2600) : undefined;
    this.#stop = () => {
      clearInterval(beat);
      gain.gain.cancelScheduledValues(sound.currentTime);
      gain.gain.setTargetAtTime(0, sound.currentTime, 0.3);
      setTimeout(() => (source.stop(), sway.stop()), 1500);
    };
  }

  #drum(sound: AudioContext): void {
    if (sound.state !== "running") return;
    for (const late of [0, 0.34]) {
      const [skin, gain, at] = [sound.createOscillator(), sound.createGain(), sound.currentTime + late];
      skin.frequency.setValueAtTime(96, at);
      skin.frequency.exponentialRampToValueAtTime(46, at + 0.18);
      gain.gain.setValueAtTime(0.09, at);
      gain.gain.exponentialRampToValueAtTime(0.0001, at + 0.32);
      skin.connect(gain).connect(sound.destination);
      skin.start(at);
      skin.stop(at + 0.34);
    }
  }
}
