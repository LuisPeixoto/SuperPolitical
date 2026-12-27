import { backend } from "../backend.ts";
import { Player } from "./player.ts";
import { Places, placeOf } from "./places.ts";
import { trackOf } from "./tracks.ts";

/** The music of the game: it follows the screens and obeys one switch (INT-06). */
class Music {
  /** This copy of the game came without the files, or the system cannot play them. */
  missing = $state(false);
  #on = false;
  #hushed = false;
  readonly #player = new Player((file) => backend.music(file));

  readonly #places = new Places();

  constructor() {
    this.#player.onmissing = () => (this.missing = true);
    document.addEventListener(
      "visibilitychange",
      () => (this.#player.hide(document.hidden), this.#places.hide(document.hidden)),
    );
    for (const kind of ["pointerdown", "keydown"] as const)
      addEventListener(kind, () => (this.#player.wake(), this.#places.wake()), { capture: true, passive: true });
  }

  follow(area: string, on: boolean): void {
    this.#on = on;
    this.#player.want(trackOf(area) ?? null);
    this.#player.turn(on && !this.#hushed);
  }

  /** Where the player is, under the music. After a defeat there is neither. */
  stand(area: string, on: boolean): void {
    const place = placeOf(area);
    this.#places.go(place, on);
    this.hush(on && place === "silence");
  }

  /** Silence, while something is said that has to be heard. */
  hush(hushed: boolean): void {
    this.#hushed = hushed;
    this.#player.turn(this.#on && !hushed);
  }

  /** Something that is worth a track of its own, wherever the player is. */
  mark(track: string): void {
    this.#player.want(track);
  }
}

export const music = new Music();
