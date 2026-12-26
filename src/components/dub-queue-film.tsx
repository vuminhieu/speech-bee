import { ArrowDownIcon, ArrowUpIcon, FilmSlateIcon, SpinnerIcon, WarningIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useState } from "react";
import { DubFilmBar } from "@/components/dub-film-bar";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { fileUrl } from "@/lib/dubbing-api";
import { countsOf, type EpisodeRow } from "@/lib/films";

interface Props {
  name: string;
  /** All episodes of the film, also those that are not in the queue. */
  rows: EpisodeRow[];
  /** How many of them are in the queue. */
  queued: number;
  disabled: boolean;
  isFirst: boolean;
  isLast: boolean;
  onOpen: () => void;
  onMove: (by: -1 | 1) => void;
  onRemove: () => void;
}

/** A film in the queue: one line for all its episodes. */
export function DubQueueFilm({ name, rows, queued, disabled, isFirst, isLast, onOpen, onMove, onRemove }: Props) {
  const [asked, setAsked] = useState(false);
  const { all, waiting, done } = countsOf(rows);
  const running = rows.find((row) => row.state === "running");
  const failed = rows.filter((row) => row.state === "failed" || row.state === "broken").length;
  const picture = (running ?? rows[0])?.summary.picture;
  return (
    <li className={cn("bg-surface-elevated/70 rounded-xl border px-2.5 py-2", running && "border-ring/50")}>
      <div className="flex items-center gap-3">
        <span className="bg-muted text-muted-foreground relative grid aspect-video w-20 shrink-0 place-items-center overflow-hidden rounded-lg">
          {picture ? <img src={fileUrl(picture)} alt="" className="absolute inset-0 size-full object-cover" /> : <FilmSlateIcon className="size-5" />}
        </span>
        <div className="min-w-0 flex-1">
          <p className="flex flex-wrap items-baseline gap-x-2.5">
            <span className="max-w-full truncate font-medium" title={name}>
              {name}
            </span>
            <span className="text-muted-foreground text-[0.8125rem] tabular-nums">
              {done}/{all} tập xong
              {waiting > 0 && <span className="text-warning">, {waiting} chờ duyệt</span>}
            </span>
            {failed > 0 && (
              <span className="text-destructive flex items-center gap-1 text-[0.8125rem]">
                <WarningIcon weight="fill" className="size-3.5 shrink-0" aria-hidden /> {failed} tập bị lỗi
              </span>
            )}
          </p>
          {running && (
            <p className="text-ring flex items-center gap-1.5 text-[0.8125rem] tabular-nums">
              <SpinnerIcon className="size-3.5 shrink-0 animate-spin" aria-hidden /> Tập {running.episode}: {running.text[0].toLowerCase() + running.text.slice(1)}
            </p>
          )}
          <DubFilmBar rows={rows} className="mt-1.5" />
        </div>
        <Button variant="outline" size="sm" disabled={disabled} onClick={onOpen} aria-label={`Xem các tập của ${name}`}>
          Xem các tập
        </Button>
        <div className="flex shrink-0">
          <Button variant="ghost" size="icon-sm" aria-label={`Đưa phim ${name} lên trước`} title="Lên trước" disabled={isFirst} onClick={() => onMove(-1)}>
            <ArrowUpIcon />
          </Button>
          <Button variant="ghost" size="icon-sm" aria-label={`Đưa phim ${name} ra sau`} title="Ra sau" disabled={isLast} onClick={() => onMove(1)}>
            <ArrowDownIcon />
          </Button>
          <Button variant="ghost" size="icon-sm" aria-label={`Bỏ phim ${name} khỏi hàng đợi`} title="Bỏ cả phim khỏi hàng đợi" onClick={() => (queued > 1 ? setAsked(true) : onRemove())}>
            <XIcon />
          </Button>
        </div>
      </div>
      {asked && (
        <AlertDialog open onOpenChange={(open) => !open && setAsked(false)}>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>
                Bỏ {queued} tập của “{name}” khỏi hàng đợi?
              </AlertDialogTitle>
              <AlertDialogDescription>Phần đã làm vẫn còn trong trang phim. Tập nào chưa xong thì phải mở từng tập để làm tiếp.</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Để nguyên</AlertDialogCancel>
              <AlertDialogAction onClick={onRemove}>Bỏ khỏi hàng đợi</AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      )}
    </li>
  );
}
