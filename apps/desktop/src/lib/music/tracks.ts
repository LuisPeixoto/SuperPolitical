import list from "../../../../../music/music.json";

export interface Track {
  file: string;
  /** Without what is repeated at both ends of a loop. */
  seconds: number;
  /** Where the loop begins inside of the file. */
  lead: number;
  loop: boolean;
}
export const tracks: Readonly<Record<string, Track>> = Object.fromEntries(
  list.tracks.map((track) => [track.file.slice(0, 2), track]),
);

/** The music of each part of the game, by the first word of its address (docs/phases/11-immersion.md). */
const parts: Record<string, readonly string[]> = {
  "01": ["", "workshop", "new", "creating", "scenarios", "shared"],
  "02": [
    "calling",
    "planet",
    "table",
    "families",
    "machine",
    ...["world", "country", "region", "city", "history", "observer", "sandbox", "economy", "bank", "trade", "energy"],
    ...["science", "companies", "company", "market", "society", "services", "safety", "migration", "environment"],
    ...["culture", "relations", "negotiation", "organizations", "forces"],
  ],
  "03": [
    "speech",
    "inner",
    "season",
    "memory",
    "today",
    "desk",
    "matters",
    "people",
    "doors",
    "promises",
    "plots",
    "inside",
    "account",
    "street",
    "menu",
    "council",
    "hall",
    "me",
    "career",
    "movements",
  ],
  "04": [
    "ours",
    "summit",
    "charter",
    ...[
      "cabinet",
      "ministries",
      "laws",
      "vote",
      "budget",
      "taxes",
      "works",
      "state",
      "advisers",
      "decisions",
      "reports",
    ],
    ...["forecasts", "month"],
  ],
  "05": ["campaign", "debate", "electorate", "parties", "found"],
  "06": ["count"],
  "07": ["war", "plenary", "crisis", "conflict", "conflicts"],
  "08": ["secret", "scandal", "person", "lobby", "justice", "intelligence", "media", "press", "network"],
  "09": ["transition"],
  "10": ["book", "back", "fall", "legacy"],
};
/** These are opened from anywhere, so they keep what is already playing. */
export const keeps: readonly string[] = ["search", "settings", "games", "gallery", "indicator", "news"];

const byArea = new Map(Object.entries(parts).flatMap(([track, areas]) => areas.map((area) => [area, track] as const)));

/** The track of a screen, or null for the ones that keep the current one. Nothing is a screen that nobody thought about. */
export function trackOf(area: string): string | null | undefined {
  return keeps.includes(area) ? null : byArea.get(area);
}
