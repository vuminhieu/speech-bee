import type { Voice } from "@/lib/api";
import { describeVoice, groupedVoices } from "@/lib/voice-list";

interface Props {
  id?: string;
  label?: string;
  voices: Voice[];
  /** Id of the voice of the video. */
  usual: string;
  /** Null for the voice of the video. */
  value: string | null;
  onChange: (voice: string | null) => void;
  className?: string;
}

/** The voice of single lines: that of the video, or another one. */
export function DubVoiceSelect({ id, label, voices, usual, value, onChange, className }: Props) {
  const gone = value !== null && !voices.some((voice) => voice.id === value);
  const usualName = voices.find((voice) => voice.id === usual)?.name;
  return (
    <select
      id={id}
      aria-label={label}
      value={value ?? ""}
      onChange={(e) => onChange(e.target.value || null)}
      className={`border-input focus-visible:border-ring focus-visible:ring-ring/50 bg-popover h-9 min-w-0 rounded-lg border px-2 outline-none focus-visible:ring-3 ${className ?? "w-full"}`}
    >
      <option value="">Giọng của video{usualName ? ` (${usualName})` : ""}</option>
      {gone && (
        <option value={value} disabled>
          Giọng không còn nữa
        </option>
      )}
      {groupedVoices(voices, value ?? usual).map((group) => (
        <optgroup key={group.label} label={group.label}>
          {group.voices.map((voice) => (
            <option key={voice.id} value={voice.id}>
              {voice.name} ({describeVoice(voice).replace(/^Giọng /, "")})
            </option>
          ))}
        </optgroup>
      ))}
    </select>
  );
}
