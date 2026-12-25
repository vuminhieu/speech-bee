import { cn } from "cn";
import { memo } from "react";

interface Props {
  /** Animates when true; rests at subtle heights when false. */
  active?: boolean;
  className?: string;
}

const DELAYS = ["0ms", "160ms", "80ms", "240ms"];
const REST_HEIGHTS = ["h-1.5", "h-3", "h-2", "h-2.5"];

/** Compact 4-bar equalizer inspired by ElevenLabs UI; GPU transform-only. */
export const AudioBars = memo(function AudioBars({ active = true, className }: Props) {
  return (
    <span className={cn("inline-flex h-3.5 items-end gap-[2px]", className)} aria-hidden>
      {DELAYS.map((delay, index) => (
        <span
          key={index}
          style={active ? { animationDelay: delay } : undefined}
          className={cn(
            "w-[2.5px] rounded-full bg-current transition-opacity duration-150",
            active ? "animate-eq-bar h-full" : cn(REST_HEIGHTS[index], "opacity-45"),
          )}
        />
      ))}
    </span>
  );
});
