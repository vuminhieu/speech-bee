import { FilmSlateIcon } from "@phosphor-icons/react";
import { Button } from "@/components/ui/button";
import { type DubbingSummary, fileUrl } from "@/lib/dubbing-api";

/** The one thing only the user can do: approving a translation. The first of them, and how many there are more. */
export function DubWaiting({ videos, disabled, onOpen }: { videos: DubbingSummary[]; disabled: boolean; onOpen: (id: string) => void }) {
  const [first, ...others] = videos;
  if (!first) return null;
  const sameFilm = first.film !== null && others.every((other) => other.film?.id === first.film?.id);
  return (
    <section aria-label="Chờ bạn duyệt" className="bg-warning-soft mb-8 flex items-center gap-3.5 rounded-2xl p-3 pr-4">
      <span className="bg-muted text-muted-foreground relative grid aspect-video w-22 shrink-0 place-items-center overflow-hidden rounded-lg">
        {first.picture ? <img src={fileUrl(first.picture)} alt="" className="absolute inset-0 size-full object-cover" /> : <FilmSlateIcon className="size-5" />}
      </span>
      <div className="min-w-0 flex-1">
        <p className="truncate font-medium" title={first.title}>
          {first.title}
        </p>
        <p className="text-warning text-sm tabular-nums">
          Dịch xong {first.lines.toLocaleString("vi-VN")} câu, chờ bạn duyệt
          {others.length > 0 && `. Còn ${others.length.toLocaleString("vi-VN")} ${sameFilm ? "tập khác của phim này" : "video khác"} cũng chờ`}
        </p>
      </div>
      <Button size="lg" disabled={disabled} onClick={() => onOpen(first.id)}>
        Duyệt bản dịch
      </Button>
    </section>
  );
}
