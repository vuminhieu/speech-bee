import { cn } from "cn";
import { useState } from "react";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { Slider } from "@/components/ui/slider";

export const MIN_SPEED = 0.5;
export const MAX_SPEED = 2;

const PRESETS = [0.75, 1, 1.25, 1.5, 2];

/** Shows the speed, and opens the ways to change it. */
export function SpeedChoice({ speed, onChange, disabled }: { speed: number; onChange: (speed: number) => void; disabled: boolean }) {
  const [open, setOpen] = useState(false);
  const shown = `${speed.toLocaleString("vi-VN")}×`;
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger
        disabled={disabled}
        aria-label={`Tốc độ đọc ${shown}`}
        title="Tốc độ đọc"
        className="bg-secondary hover:bg-accent hover:text-accent-foreground aria-expanded:bg-accent aria-expanded:text-accent-foreground focus-visible:ring-ring/50 h-11 min-w-14 shrink-0 cursor-pointer rounded-full px-3 font-semibold tabular-nums transition-colors duration-150 outline-none focus-visible:ring-3 disabled:pointer-events-none disabled:opacity-50"
      >
        {shown}
      </PopoverTrigger>
      {/* Ctrl with a number goes to another screen, where this must not stay. */}
      <PopoverContent side="top" className="w-72" aria-label="Tốc độ đọc" onKeyDown={(e) => (e.ctrlKey || e.metaKey) && setOpen(false)}>
        <div className="mb-3 flex items-center gap-3">
          <Slider aria-label="Tốc độ đọc" min={MIN_SPEED} max={MAX_SPEED} step={0.05} value={[speed]} onValueChange={([value]) => onChange(value)} />
          <span className="w-10 shrink-0 text-right text-sm font-medium tabular-nums">{shown}</span>
        </div>
        <div className="flex justify-between gap-1" role="group" aria-label="Mốc tốc độ nhanh">
          {PRESETS.map((preset) => {
            const chosen = Math.abs(speed - preset) < 0.01;
            return (
              <button
                key={preset}
                type="button"
                aria-pressed={chosen}
                onClick={() => {
                  onChange(preset);
                  setOpen(false);
                }}
                className={cn(
                  "focus-visible:ring-ring/50 h-8 flex-1 cursor-pointer rounded-full text-sm tabular-nums transition-colors duration-150 outline-none focus-visible:ring-3",
                  chosen ? "bg-accent text-accent-foreground font-medium" : "hover:bg-muted",
                )}
              >
                {preset.toLocaleString("vi-VN")}×
              </button>
            );
          })}
        </div>
      </PopoverContent>
    </Popover>
  );
}
