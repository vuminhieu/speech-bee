import { ArrowClockwiseIcon, CheckIcon, FilmSlateIcon, FolderOpenIcon, PlayIcon, SpinnerIcon, StopIcon, TrashIcon, XIcon, XLogoIcon, YoutubeLogoIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useState } from "react";
import { toast } from "sonner";
import { DownloadDeleteDialog } from "@/components/download-delete-dialog";
import { StudioProgress } from "@/components/motion-primitives";
import { Button } from "@/components/ui/button";
import type { ActiveDownload } from "@/hooks/use-downloads";
import { type Download, type DownloadProgress, playDownload, showDownload } from "@/lib/download-api";
import { quality, secondsLeft } from "@/lib/download-text";
import { clock, errorMessage, fileSize, percent } from "@/lib/format";
import { roughDuration } from "@/lib/speech-estimate";

interface Props {
  download: Download;
  /** Null when it neither runs nor waits. */
  active: ActiveDownload | null;
  onStart: () => void;
  onStop: () => void;
  onRemove: () => void;
  /** Moves the files to the recycle bin too. */
  onDelete: () => void;
  /** Null while another video is being dubbed. */
  onDub: ((path: string) => void) | null;
}

function doing({ progress, stopping }: ActiveDownload): string {
  if (stopping) return "Đang dừng…";
  if (progress === null) return "Đang chờ đến lượt";
  if (progress.step === "reading") return "Đang đọc link…";
  if (progress.step === "joining") return "Đang ghép hình và tiếng…";
  return amounts(progress);
}

/** "137 / 190 MB, 14 MB/giây, còn khoảng 5 giây" */
function amounts(progress: DownloadProgress): string {
  const { bytes, total, speed } = progress;
  const left = secondsLeft(progress);
  const size = total === null ? fileSize(bytes) : `${fileSize(bytes).replace(" MB", "")} / ${fileSize(total)}`;
  return [size, speed && `${fileSize(speed)}/giây`, left !== null && `còn ${roughDuration(left)}`].filter(Boolean).join(", ");
}

export function DownloadRow({ download, active, onStart, onStop, onRemove, onDelete, onDub }: Props) {
  const { id, site, url, files, error, bytes } = download;
  const [deleting, setDeleting] = useState(false);
  const info = active?.progress?.info ?? download.info;
  const name = info?.title ?? url;
  const isDone = !active && bytes !== null;
  const isGone = !active && files.length > 0 && bytes === null;
  const share = active?.progress?.share ?? 0;
  const facts = info && [quality(info), info.seconds !== null && clock(info.seconds), isDone && fileSize(bytes), isDone && files.length > 1 && `${files.length} video`];
  const SiteIcon = site === "x" ? XLogoIcon : YoutubeLogoIcon;
  const open = (opening: Promise<void>) => void opening.catch((e) => toast.error(errorMessage(e)));

  return (
    <li aria-label={name} className="hover:bg-muted/40 flex items-start gap-4 rounded-xl border-t px-3 py-4 transition-colors duration-150 first:border-t-0">
      <span
        className={cn(
          "hexagon mt-0.5 grid h-10 w-9 shrink-0 place-items-center transition-colors duration-200",
          isDone ? "bg-success-soft text-success" : active ? "bg-primary text-primary-foreground" : "bg-muted text-muted-foreground",
        )}
      >
        {isDone ? <CheckIcon weight="bold" className="size-5" /> : <SiteIcon weight="fill" className="size-5" />}
      </span>
      <div className="min-w-0 flex-1">
        <p className="selectable truncate font-medium" title={name}>
          {name}
        </p>
        {facts && <p className="text-muted-foreground text-sm tabular-nums">{facts.filter(Boolean).join(" · ")}</p>}
        {active ? (
          <div className="mt-2.5 flex items-center gap-3">
            <StudioProgress
              value={active.progress === null || active.progress.step === "reading" ? null : share}
              label={`Tiến độ tải ${name}`}
              size="md"
              className="min-w-24 flex-1"
            />
            <span className="w-11 shrink-0 text-right font-semibold tabular-nums">{percent(share)}%</span>
            <span className="text-muted-foreground w-88 shrink-0 truncate text-sm tabular-nums">{doing(active)}</span>
          </div>
        ) : error ? (
          <p role="alert" className="selectable text-destructive mt-1 text-sm break-words">
            {error}
          </p>
        ) : isGone ? (
          <p className="text-muted-foreground mt-1 text-sm">Không còn tệp này trong {download.folder}. Có thể đã bị xóa hoặc chuyển đi.</p>
        ) : (
          !isDone && <p className="text-muted-foreground mt-1 text-sm">Chưa tải xong. Phần đã tải vẫn được giữ.</p>
        )}
      </div>
      <div className="flex shrink-0 items-center gap-2">
        {active && (
          <Button variant="outline" disabled={active.stopping} onClick={onStop}>
            {active.stopping ? <SpinnerIcon className="animate-spin" /> : <StopIcon weight="fill" />} Dừng
          </Button>
        )}
        {isDone && (
          <>
            <Button variant="outline" onClick={() => open(showDownload(id))}>
              <FolderOpenIcon weight="fill" /> Mở thư mục
            </Button>
            <Button variant="outline" onClick={() => open(playDownload(id))}>
              <PlayIcon /> Xem video
            </Button>
            <Button variant="outline" disabled={onDub === null} title={onDub ? undefined : "Đang lồng tiếng một video khác"} onClick={() => onDub?.(files[0])}>
              <FilmSlateIcon /> Lồng tiếng
            </Button>
          </>
        )}
        {!active && !isDone && (
          <Button variant="outline" onClick={onStart}>
            <ArrowClockwiseIcon /> {isGone ? "Tải lại" : error ? "Thử lại" : "Tải tiếp"}
          </Button>
        )}
        {isDone && (
          <Button variant="ghost" size="icon" aria-label={`Xóa video ${name}`} title="Xóa video, chuyển vào Thùng rác" onClick={() => setDeleting(true)}>
            <TrashIcon />
          </Button>
        )}
        {!active && (
          <Button variant="ghost" size="icon" aria-label={`Bỏ ${name} khỏi danh sách`} title={isDone ? "Bỏ khỏi danh sách, tệp vẫn còn" : "Bỏ khỏi danh sách"} onClick={onRemove}>
            <XIcon />
          </Button>
        )}
      </div>
      {deleting && <DownloadDeleteDialog key={id} id={id} name={name} onClose={() => setDeleting(false)} onDelete={onDelete} />}
    </li>
  );
}
