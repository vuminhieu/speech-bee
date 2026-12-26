import { cn } from "cn";
import type { ThemeChoice } from "@/lib/settings";

/** Mini desktop preview swatch for Light, Dark, and System themes. */
export function ThemePreview({ mode }: { mode: ThemeChoice }) {
  if (mode === "system") {
    return (
      <div aria-hidden className="border-border/80 relative flex h-20 overflow-hidden rounded-xl border">
        <div className="flex w-1/2 bg-[#2436d8] p-2">
          <div className="w-4 space-y-1 pr-1">
            <span className="block h-1.5 w-2 rounded-full bg-white" />
            <span className="block h-1 rounded-full bg-white/50" />
            <span className="block h-1 rounded-full bg-white/30" />
          </div>
          <div className="min-w-0 flex-1 overflow-hidden rounded-l-md bg-[#ffffff] p-1.5">
            <span className="block h-1.5 w-8 rounded-full bg-[#0d1130]/20" />
            <span className="mt-1.5 block h-2.5 w-6 rounded bg-[#2f43fa]" />
          </div>
        </div>
        <div className="flex w-1/2 bg-[#0b1030] p-2">
          <div className="min-w-0 flex-1 overflow-hidden rounded-r-md bg-[#171c3d] p-1.5">
            <span className="block h-1.5 w-8 rounded-full bg-[#eceefc]/25" />
            <span className="mt-1.5 block h-2.5 w-6 rounded bg-[#4a5cff]" />
          </div>
        </div>
      </div>
    );
  }
  const dark = mode === "dark";
  return (
    <div
      aria-hidden
      className={cn(
        "border-border/80 flex h-20 gap-1.5 overflow-hidden rounded-xl border p-2",
        dark ? "bg-[#0b1030]" : "bg-[#2436d8]",
      )}
    >
      <div className="w-7 space-y-1.5 pt-0.5">
        <span className="hexagon block h-2.5 w-2 bg-white" />
        <span className={cn("block h-1.5 rounded-full", dark ? "bg-[#8f9bff]/50" : "bg-white/60")} />
        <span className={cn("block h-1.5 w-5 rounded-full", dark ? "bg-[#8f9bff]/30" : "bg-white/40")} />
      </div>
      <div className={cn("flex flex-1 flex-col justify-between rounded-lg p-2", dark ? "bg-[#171c3d]" : "bg-[#ffffff]")}>
        <div className="space-y-1">
          <span className={cn("block h-1.5 w-14 rounded-full", dark ? "bg-[#eceefc]/30" : "bg-[#0d1130]/20")} />
          <span className={cn("block h-1 w-20 rounded-full", dark ? "bg-[#eceefc]/15" : "bg-[#0d1130]/10")} />
        </div>
        <span className="block h-3 w-10 self-end rounded-md bg-[#2f43fa]" />
      </div>
    </div>
  );
}
