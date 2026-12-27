/** What the engine says about a life in public. The shapes are the ones of crates/sp-session/src/circle.rs. */
import type { BondInfo, GroupName, Said } from "./story.ts";
import type { Day } from "./types.ts";

export interface ScandalInfo {
  line: string;
  /** 0 a whisper, 1 the paper, 2 an inquiry, 3 a hearing and 4 over. */
  step: number;
  since: Day;
  next: Day;
  /** 0 nothing yet, 1 the truth, 2 a denial, 3 somebody else and 4 paid silence. */
  answer: number;
  /** 0 goes on, 1 survived, 2 with a scar and 3 lost. */
  end: number;
  heat: number;
  versions: { who: BondInfo; says: number }[];
}
export interface PublicInfo {
  scandals: ScandalInfo[];
  health: number;
  ill: number;
  guard: number;
  threat: number;
  tired: number;
  peace: number;
  tension: number;
  season: { office: string; since: Day; act: number; points: { day: Day; pull: number; title: Said }[] } | null;
  /** Days until another speech is heard. */
  speech: number;
  hour: number;
}
export interface SpeechWords {
  theme: number;
  promise: number;
  enemy: number;
  tone: number;
}
export type HeardInfo = { group: GroupName; by: number }[][];
export interface AgesInfo {
  customs: { id: "families" | "drugs" | "week" | "machines" | "meat" | "borders"; at: number }[];
  dates: { kind: number; day: Day; event: number; weight: number }[];
}
export interface PublicQuestions {
  public: Record<string, never>;
  rehearse: SpeechWords;
  ages: { country: number };
}
export interface PublicAnswers {
  public: PublicInfo | null;
  rehearse: HeardInfo;
  ages: AgesInfo | null;
}
