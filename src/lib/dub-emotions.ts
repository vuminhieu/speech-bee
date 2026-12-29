import type { DubLine, Emotion } from "./dubbing-api.ts";

/** Heard and compared: stronger ones were never better, so there is no choice of strength. */
export const EMOTIONS: readonly { id: Emotion; name: string }[] = [
  { id: "usual", name: "Bình thường" },
  { id: "happy", name: "Vui" },
  { id: "sad", name: "Buồn" },
  { id: "angry", name: "Giận" },
];

/** What a line has of its own when it is read, or null. `voiceName` is null when it has the voice of the video. */
export function describeReading(voiceName: string | null, emotion: DubLine["emotion"]): string | null {
  const name = emotion === "usual" ? null : EMOTIONS.find(({ id }) => id === emotion)?.name;
  return [voiceName !== null && `Giọng: ${voiceName}`, name && `Cảm xúc: ${name}`].filter(Boolean).join(" · ") || null;
}
