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
      className="flex min-w-0 flex-1 items-center gap-0.5"
    >
      {Array.from({ length: cells }, (_, i) => {
        const done = i < filled;
        const current = i === filled;
        return (
          <span
            key={i}
            className={cn(
              "hexagon h-5.5 max-w-[1.2rem] flex-1 transition-[background-color,transform] duration-200",
              done ? "bg-primary scale-100" : current ? "bg-ring/65 scale-105 animate-pulse" : "bg-muted scale-95",
            )}
          />
        );
      })}
    </div>
  );
}
