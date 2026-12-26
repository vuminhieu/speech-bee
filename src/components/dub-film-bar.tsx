import { cn } from "cn";
import { type EpisodeRow, type EpisodeState, segmentsOf } from "@/lib/films";

const COLOURS: Record<EpisodeState, string> = {
  done: "bg-success",
  waiting: "bg-warning",
  running: "bg-ring",
  queued: "bg-muted-foreground/25",
  open: "bg-muted-foreground/50",
  failed: "bg-destructive",
  broken: "bg-destructive",
};

/** How far each episode is. The same has to be said in words beside it. */
export function DubFilmBar({ rows, className }: { rows: EpisodeRow[]; className?: string }) {
  if (rows.length === 0) return null;
  return (
    <div className={cn("flex gap-0.5", className)} aria-hidden>
      {segmentsOf(rows).map(({ state, size }, index) => (
        <span key={index} style={{ flexGrow: size }} className={cn("h-1.5 basis-0 rounded-full transition-colors duration-300", COLOURS[state])} />
      ))}
    </div>
  );
}
