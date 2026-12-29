import { EMOTIONS } from "@/lib/dub-emotions";
import type { Emotion } from "@/lib/dubbing-api";

interface Props {
  id?: string;
  label?: string;
  value: Emotion;
  onChange: (emotion: Emotion) => void;
  className?: string;
}

/** How a single line is read. */
export function DubEmotionSelect({ id, label, value, onChange, className }: Props) {
  return (
    <select
      id={id}
      aria-label={label}
      value={value}
      onChange={(e) => onChange(e.target.value as Emotion)}
      className={`border-input focus-visible:border-ring focus-visible:ring-ring/50 bg-popover h-9 min-w-0 rounded-lg border px-2 outline-none focus-visible:ring-3 ${className ?? "w-full"}`}
    >
      {EMOTIONS.map(({ id, name }) => (
        <option key={id} value={id}>
          {name}
        </option>
      ))}
    </select>
  );
}
