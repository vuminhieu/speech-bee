import { cn } from "cn";
import type { SpeechProgress } from "@/lib/api";

const MAX_CELLS = 24;

/** A row of honeycomb cells that fills up. Long texts have several parts per cell. */
export function HoneycombProgress({ progress }: { progress: SpeechProgress }) {
  const cells = Math.min(MAX_CELLS, progress.total);
  const filled = Math.floor(progress.share * cells);
  return (
    <div
      role="progressbar"
      aria-label="Tiến độ đọc"
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(progress.share * 100)}
      className="flex min-w-0 flex-1 gap-0.5"
    >
      {Array.from({ length: cells }, (_, i) => (
        <span
          key={i}
          className={cn("hexagon h-5 max-w-[1.1rem] flex-1 transition-colors duration-200", i < filled ? "bg-ring" : "bg-muted", i === filled && "animate-pulse bg-input")}
        />
      ))}
    </div>
  );
}
