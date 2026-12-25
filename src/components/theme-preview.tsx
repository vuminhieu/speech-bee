import { cn } from "cn";
import type { ThemeChoice } from "@/lib/settings";

/** Mini desktop preview swatch for Light, Dark, and System themes. */
export function ThemePreview({ mode }: { mode: ThemeChoice }) {
  if (mode === "system") {
    return (
      <div aria-hidden className="border-border/80 relative flex h-20 overflow-hidden rounded-xl border">
        <div className="flex w-1/2 bg-[#e9efec] p-2">
          <div className="w-4 space-y-1 pr-1">
            <span className="block h-1.5 w-2 rounded-full bg-[#f2b01e]" />
            <span className="block h-1 rounded-full bg-[#192220]/25" />
            <span className="block h-1 rounded-full bg-[#192220]/15" />
          </div>
          <div className="min-w-0 flex-1 overflow-hidden rounded-l-md bg-[#fafcfb] p-1.5">
            <span className="block h-1.5 w-8 rounded-full bg-[#192220]/20" />
            <span className="mt-1.5 block h-2.5 w-6 rounded bg-[#f2b01e]" />
          </div>
        </div>
        <div className="flex w-1/2 bg-[#111615] p-2">
          <div className="min-w-0 flex-1 overflow-hidden rounded-r-md bg-[#18201e] p-1.5">
            <span className="block h-1.5 w-8 rounded-full bg-[#e8eeec]/25" />
            <span className="mt-1.5 block h-2.5 w-6 rounded bg-[#f5ba34]" />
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
        dark ? "bg-[#111615]" : "bg-[#e9efec]",
      )}
    >
      <div className="w-7 space-y-1.5 pt-0.5">
        <span className="hexagon block h-2.5 w-2 bg-[#f2b01e]" />
        <span className={cn("block h-1.5 rounded-full", dark ? "bg-[#2a3632]" : "bg-[#cfd9d4]")} />
        <span className={cn("block h-1.5 w-5 rounded-full", dark ? "bg-[#2a3632]/70" : "bg-[#cfd9d4]/70")} />
      </div>
      <div className={cn("flex flex-1 flex-col justify-between rounded-lg p-2", dark ? "bg-[#18201e]" : "bg-[#fafcfb]")}>
        <div className="space-y-1">
          <span className={cn("block h-1.5 w-14 rounded-full", dark ? "bg-[#e8eeec]/30" : "bg-[#192220]/20")} />
          <span className={cn("block h-1 w-20 rounded-full", dark ? "bg-[#e8eeec]/15" : "bg-[#192220]/10")} />
        </div>
        <span className="block h-3 w-10 self-end rounded-md bg-[#f2b01e]" />
      </div>
    </div>
  );
}
