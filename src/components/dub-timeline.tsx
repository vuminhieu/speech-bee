import { cn } from "cn";
import { type PointerEvent, useRef } from "react";
import { isShortened, lineAt, lineProblem, timeOf } from "@/lib/dub-lines";
import type { DubLine } from "@/lib/dubbing-api";

/** Seconds in sight. */
const SHOWN = 60;

// The shortened ones also differ in shape: their colour alone is too close to the usual one.
const KINDS = [
  { name: "Vừa vặn", color: "bg-(--wave)" },
  { name: "Đã rút gọn", color: "bg-shortened shadow-[inset_0_4px_0_var(--card)] border border-shortened" },
  { name: "Cần xem", color: "bg-destructive" },
  { name: "Giữ tiếng gốc", color: "border border-(--wave)" },
];

/** Without a voice nothing is read, shortened or late. */
const SUBTITLE_KINDS = [{ ...KINDS[0], name: "Có phụ đề" }, KINDS[2], { ...KINDS[3], name: "Không phụ đề" }];

function colorOf(line: DubLine): string {
  if (line.skip) return KINDS[3].color;
  if (lineProblem(line)) return KINDS[2].color;
  return (isShortened(line) ? KINDS[1] : KINDS[0]).color;
}

interface Props {
  lines: DubLine[];
  readAloud: boolean;
  seconds: number;
  onSeek: (seconds: number) => void;
}

/** The lines of the minute being played. Only for the mouse: the slider and the list do the same for the keyboard. */
export function DubTimeline({ lines, readAloud, seconds, onSeek }: Props) {
  const bar = useRef<HTMLDivElement>(null);
  const start = Math.floor(seconds / SHOWN) * SHOWN;
  const shown = lines.slice(Math.max(0, lineAt(lines, start) - 1), lineAt(lines, start + SHOWN) + 2);
  const place = (time: number) => `${(100 * (time - start)) / SHOWN}%`;
  const jump = (e: PointerEvent) => {
    const { left, width } = bar.current!.getBoundingClientRect();
    onSeek(start + (SHOWN * (e.clientX - left)) / width);
  };
  return (
    <div aria-hidden>
      <div ref={bar} onPointerDown={jump} className="bg-background/90 relative h-10 cursor-pointer overflow-hidden rounded-xl border shadow-[inset_0_1px_2px_rgb(0_0_0/0.05)]">
        {shown.map((line) => {
          const { from, to } = timeOf(line);
          const isNow = from <= seconds && seconds < to;
          return (
            <span
              key={line.start}
              className={cn(
                "absolute inset-y-2 rounded-sm transition-[transform,box-shadow] duration-150",
                colorOf(line),
                isNow && "ring-primary z-10 scale-y-110 ring-2",
              )}
              style={{ left: place(from), width: `${Math.max(0.4, (100 * (to - from)) / SHOWN)}%` }}
            />
          );
        })}
        <span
          className="bg-primary absolute inset-y-0 z-20 w-[2.5px] shadow-[0_0_8px_var(--primary)]"
          style={{ left: place(seconds) }}
        />
      </div>
      <p className="text-muted-foreground mt-2 flex flex-wrap gap-x-4 gap-y-1 text-[0.8125rem]">
        {(readAloud ? KINDS : SUBTITLE_KINDS).map(({ name, color }) => (
          <span key={name} className="flex items-center gap-1.5">
            <span className={cn("size-2.5 rounded-sm", color)} />
            {name}
          </span>
        ))}
      </p>
    </div>
  );
}
