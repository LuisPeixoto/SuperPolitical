import type { PersonCard } from "../engine/types.ts";
import { i18n } from "../i18n/index.svelte.ts";
import type { Mood } from "../ui/face.ts";

/** Says a line with the voice of the system. Each person has a pitch and a pace of their own, always the same, and what they feel moves both. */
const moods: Partial<Record<Mood, readonly [pitch: number, pace: number]>> = {
  laugh: [0.15, 0.1],
  smile: [0.06, 0.03],
  angry: [-0.06, 0.12],
  hurt: [-0.08, -0.12],
  tired: [-0.12, -0.16],
  afraid: [0.14, 0.14],
  cold: [-0.1, -0.06],
};

export const canSpeak = (): boolean => typeof speechSynthesis !== "undefined";

export function speak(text: string, who?: PersonCard, mood?: Mood | null): void {
  if (!canSpeak()) return;
  speechSynthesis.cancel();
  const line = new SpeechSynthesisUtterance(text.replace(/[“”]/g, ""));
  line.lang = i18n.language;
  const voices = speechSynthesis
    .getVoices()
    .filter((voice) => voice.lang.replace("_", "-").startsWith(i18n.language.slice(0, 2)));
  if (voices.length) line.voice = voices[(who?.id ?? 0) % voices.length]!;
  const own = who ? ((who.id * 37) % 21) / 100 - 0.1 : 0;
  const [pitch, pace] = moods[mood ?? "calm"] ?? [0, 0];
  const age = who && who.age < 15 ? 0.45 : who && who.age > 65 ? -0.12 : 0;
  line.pitch = Math.max(0.3, Math.min(1.8, (who && !who.female ? 0.8 : 1.1) + own + age + pitch));
  line.rate = 1 + own / 2 + pace;
  speechSynthesis.speak(line);
}

export const hush = (): void => void (canSpeak() && speechSynthesis.cancel());
