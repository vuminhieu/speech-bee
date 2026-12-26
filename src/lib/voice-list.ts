/** Which voices are shown where, and in what order. */
import type { Region, Voice, VoiceStyle } from "./api.ts";
import { plainText } from "./plain-text.ts";

/** The voice made for the channel; new dubbings start with it until the user decides otherwise. */
const FIRST_DUBBING_VOICE = "giong_kenh_cu";

export const STYLES: Record<VoiceStyle, string> = { tu_nhien: "tự nhiên", tin_tuc: "tin tức", doc_truyen: "kể chuyện" };

export type VoiceScope = "all" | "own" | "favorite" | "hidden";

export interface VoiceFilter {
  search: string;
  scope: VoiceScope;
  region: Region | null;
  gender: "male" | "female" | null;
  style: VoiceStyle | null;
}

export const NO_FILTER: VoiceFilter = { search: "", scope: "all", region: null, gender: null, style: null };

const inScope = (voice: Voice, scope: VoiceScope) =>
  scope === "hidden" ? voice.hidden : !voice.hidden && (scope === "all" || (scope === "own" ? voice.custom : voice.favorite));

/** What is not known about a voice does not match either. */
export function findVoices(voices: Voice[], { search, scope, region, gender, style }: VoiceFilter): Voice[] {
  const wanted = plainText(search.trim());
  return voices.filter(
    (voice) =>
      inScope(voice, scope) &&
      (region === null || voice.region === region) &&
      (gender === null || voice.gender === gender) &&
      (style === null || voice.style === style) &&
      (plainText(voice.name).includes(wanted) || plainText(voice.originalName ?? "").includes(wanted)),
  );
}

/** The voice to show details of: the one looked at while it is in the list, else the one in use, else the first. */
export function shownVoice(found: Voice[], viewed: string | null, inUse: string | undefined): Voice | undefined {
  return found.find((voice) => voice.id === viewed) ?? found.find((voice) => voice.id === inUse) ?? found[0];
}

/** What takes the place of a voice that goes away: the next one, or the one before the last. */
export function neighbour(found: Voice[], id: string): Voice | undefined {
  const index = found.findIndex((voice) => voice.id === id);
  return index < 0 ? undefined : (found[index + 1] ?? found[index - 1]);
}

/** The voices to choose from: favorites first, without hidden ones unless one is in use. */
export function offeredVoices(voices: Voice[], inUse: string | undefined): Voice[] {
  const offered = voices.filter((voice) => !voice.hidden || voice.id === inUse);
  return [...offered.filter((voice) => voice.favorite), ...offered.filter((voice) => !voice.favorite)];
}

/** The same in groups, each voice only once. */
export function groupedVoices(voices: Voice[], inUse: string | undefined): { label: string; voices: Voice[] }[] {
  const offered = offeredVoices(voices, inUse);
  const groups = [
    { label: "Yêu thích", voices: offered.filter((voice) => voice.favorite) },
    { label: "Của tôi", voices: offered.filter((voice) => !voice.favorite && voice.custom) },
    { label: "Có sẵn", voices: offered.filter((voice) => !voice.favorite && !voice.custom) },
  ];
  return groups.filter((group) => group.voices.length > 0);
}

/** What new dubbings start with. */
export function dubbingVoice(voices: Voice[], chosen: string | null, speaking: Voice | undefined): Voice | undefined {
  const byId = (id: string | null) => voices.find((voice) => voice.id === id);
  return byId(chosen) ?? byId(FIRST_DUBBING_VOICE) ?? speaking;
}

/** "Giọng nữ, miền Bắc, tin tức" */
export function describeVoice(voice: Voice): string {
  if (voice.custom) return "Giọng của tôi";
  const gender = voice.gender === "female" ? "Giọng nữ" : voice.gender === "male" ? "Giọng nam" : "Giọng có sẵn";
  return [gender, voice.region && `miền ${voice.region}`, voice.style && STYLES[voice.style]].filter(Boolean).join(", ");
}

/** The same for tight places, where the word "giọng" goes without saying. */
export function describeBriefly(voice: Voice): string {
  const words = describeVoice(voice).replace(/^Giọng /, "");
  return words[0].toUpperCase() + words.slice(1);
}

/** Of the first and the last word: a Vietnamese given name comes last. */
export function initials(name: string): string {
  const words = name.normalize("NFC").trim().split(/\s+/);
  const picked = words.length > 1 ? [words[0], words[words.length - 1]] : words;
  return picked.map((word) => [...word][0] ?? "").join("").toLocaleUpperCase("vi");
}

export function voiceTint(voice: Voice): string {
  if (voice.custom) return "bg-(image:--region-own)";
  if (voice.region === "Trung") return "bg-(image:--region-central)";
  if (voice.region === "Nam") return "bg-(image:--region-south)";
  return "bg-(image:--region-north)";
}
