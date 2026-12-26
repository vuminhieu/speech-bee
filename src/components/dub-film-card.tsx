import { FilmSlateIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { fileUrl } from "@/lib/dubbing-api";
import { countsOf, type EpisodeRow } from "@/lib/films";

/** The way to the page of a film, among the single videos. */
export function DubFilmCard({ name, rows, disabled, onOpen }: { name: string; rows: EpisodeRow[]; disabled: boolean; onOpen: () => void }) {
  const picture = rows.find((row) => row.summary.picture)?.summary.picture;
  const { all, waiting, done } = countsOf(rows);
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onOpen}
      className="group bg-surface-elevated/70 hover:bg-surface-elevated hover:border-ring/40 focus-visible:ring-ring/50 studio-surface block w-full cursor-pointer rounded-2xl border p-2 text-left transition-[transform,border-color,background-color] duration-200 outline-none hover:-translate-y-0.5 focus-visible:ring-3 disabled:cursor-not-allowed"
    >
      <span className="relative block pt-1.5">
        {/* More pictures behind the first one. */}
        <span className="bg-muted-foreground/35 absolute inset-x-3 top-0 h-6 rounded-t-xl" aria-hidden />
        <span className="bg-muted text-muted-foreground relative grid aspect-video place-items-center overflow-hidden rounded-xl">
          {picture ? <img src={fileUrl(picture)} alt="" className="absolute inset-0 size-full object-cover" /> : <FilmSlateIcon className="size-8" />}
          <span className="absolute right-1.5 bottom-1.5 rounded-md bg-black/75 px-1.5 py-0.5 text-[0.7rem] font-medium text-white tabular-nums">{all} tập</span>
        </span>
      </span>
      <span className="mt-2.5 block truncate px-1 font-medium" title={name}>
        {name}
      </span>
      <span className={cn("mt-0.5 block truncate px-1 pb-0.5 text-xs font-medium", waiting > 0 ? "text-warning" : all > 0 && done === all ? "text-success" : "text-muted-foreground")}>
        {waiting > 0 ? `${waiting} tập chờ duyệt` : all === 0 ? "Chưa có tập nào" : `Đã xong ${done}/${all}`}
      </span>
    </button>
  );
}
