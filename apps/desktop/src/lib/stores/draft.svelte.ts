import type { Character, Day, TraitsInfo } from "../engine/types.ts";

/** What the player is choosing for a new game, kept while they go from one step to the next. */
class Draft {
  mode = $state<"career" | "observer" | "sandbox">("career");
  start = $state<Day>(Date.UTC(2026, 0, 1) / 864e5);
  seed = $state(newSeed());
  forward = $state(false);
  mortal = $state(true);
  town = $state<number | null>(null);
  townName = $state("");
  country = $state<number | null>(null);
  given = $state("");
  family = $state("");
  female = $state(true);
  age = $state(29);
  traits = $state<TraitsInfo | null>(null);
  /** A day of the past to begin on, or the file of a scenario, which says when it begins. */
  base = $state<string | null>(null);
  scenario = $state<string | null>(null);
  /** What to do with this life, how hard it is and a start that was written before. */
  way = $state<number | null>(null);
  hard = $state(1);
  opening = $state<number | null>(null);
  /** The office to begin with, or nothing. */
  office = $state<string | null>(null);

  again(): void {
    [this.seed, this.office, this.base, this.scenario] = [newSeed(), null, null, null];
    [this.way, this.hard, this.opening] = [null, 1, null];
    [this.town, this.country, this.traits, this.given, this.family, this.townName] = [null, null, null, "", "", ""];
  }

  /** The character as the engine wants it, or nothing when it is the world alone. */
  character(): Character | null {
    if (this.mode !== "career" || this.town === null || !this.traits) return null;
    const { given, family, female, town, mortal, office } = this;
    // Born about the middle of the year, so the age is right on the first day whatever it is.
    const birth = this.start - Math.round(this.age * 365.25 + 180);
    return { given, family, female, birth, town, mortal, office, traits: $state.snapshot(this.traits) };
  }
}

/** Short enough to write down and to tell a friend. */
export function newSeed(): string {
  const letters = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
  const pick = () => letters[Math.floor(Math.random() * letters.length)];
  return `PLENARIO-${Array.from({ length: 5 }, pick).join("")}`;
}

export const draft = new Draft();
