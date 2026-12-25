import { cn } from "cn";
import { fileSize } from "@/lib/format";

export interface StorageSegment {
  id: string;
  label: string;
  bytes: number;
  color: string;
}

interface Props {
  segments: StorageSegment[];
  total: number;
}

/** Visual multi-segment storage capacity bar with accessible breakdown legend. */
export function StorageBar({ segments, total }: Props) {
  const nonEmpty = segments.filter((s) => s.bytes > 0);
  return (
    <div className="mb-5">
      <div
        role="img"
        aria-label={`Tổng dung lượng ${fileSize(total)}`}
        className="bg-muted flex h-3 w-full overflow-hidden rounded-full p-0.5 shadow-[inset_0_1px_2px_rgb(0_0_0/0.06)]"
      >
        {total > 0 &&
          nonEmpty.map((segment) => {
            const pct = (segment.bytes / total) * 100;
            return (
              <span
                key={segment.id}
                title={`${segment.label}: ${fileSize(segment.bytes)} (${Math.round(pct)}%)`}
                className={cn("h-full first:rounded-l-full last:rounded-r-full transition-[width] duration-300 ease-out", segment.color)}
                style={{ width: `${Math.max(1.5, pct)}%` }}
              />
            );
          })}
      </div>
      <div className="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-xs">
        {segments.map((segment) => (
          <span key={segment.id} className="text-muted-foreground flex items-center gap-1.5">
            <span className={cn("size-2.5 rounded-full", segment.color)} aria-hidden />
            <span>{segment.label}</span>
            <span className="text-foreground font-medium tabular-nums">{segment.bytes === 0 ? "0" : fileSize(segment.bytes)}</span>
          </span>
        ))}
      </div>
    </div>
  );
}
