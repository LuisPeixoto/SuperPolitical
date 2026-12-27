import { ask } from "../engine/client.ts";
import type { CastInfo, Said, StoryInfo, Tale } from "../engine/story.ts";
import { i18n } from "../i18n/index.svelte.ts";
import { faceKey, type Mood } from "../ui/face.ts";
import { game } from "./game.svelte.ts";
import { tellRefusal } from "./refusal.ts";

/** Who wears what they wear at home or at work with the hands. The others came in a jacket. */
const plain = new Set([
  ...["partner", "child", "mother", "father", "neighbour", "docker", "baker", "cook", "sweeper", "bus-driver"],
  ...["chess-man", "lost-father", "old-teacher"],
]);

export const inWords = (said: Said | null | undefined): string =>
  said ? said[i18n.language === "en" ? "en" : "pt"] : "";

/** The face of somebody in a scene, with what they feel now. */
export const faceOf = ({ person, key }: CastInfo, mood: Mood | null = null, bare = false): string =>
  faceKey({
    ...person,
    seed: person.id,
    you: false,
    mood: mood ?? undefined,
    bare,
    plain: plain.has(key ?? ""),
  });

/** The day of the player: what can be lived, the scene that is open and what stays for tomorrow. */
class Story {
  now = $state.raw<StoryInfo | null>(null);
  loaded = $state(false);
  busy = $state(false);

  async load(): Promise<void> {
    this.now = game.open ? await ask("story", {}) : null;
    this.loaded = true;
  }

  async do(tale: Tale): Promise<boolean> {
    if (this.busy) return false;
    this.busy = true;
    try {
      const answer = await ask("tale", tale);
      if (answer.refused) {
        tellRefusal(answer);
        await this.load();
        return false;
      }
      await this.load();
      return true;
    } finally {
      this.busy = false;
    }
  }
}

export const story = new Story();
