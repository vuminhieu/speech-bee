import { ArrowClockwiseIcon, ArrowDownIcon, ArrowUpIcon, CheckIcon, FilmSlateIcon, FolderOpenIcon, PauseIcon, PlayIcon, SpinnerIcon, WarningIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { toast } from "sonner";
import { DubQueueFilm } from "@/components/dub-queue-film";
import { StudioProgress } from "@/components/motion-primitives";
import { Button } from "@/components/ui/button";
import type { DubbingQueueState } from "@/hooks/use-dubbing-queue";
import { canOpen, grouped, hasWork, itemState, type QueueTone } from "@/lib/dub-queue";
import { type DubbingSummary, fileUrl, showDubbedVideo } from "@/lib/dubbing-api";
import type { Film } from "@/lib/film-api";
import { episodesOfFilm } from "@/lib/films";
import { clock, errorMessage } from "@/lib/format";

const TONES: Record<QueueTone, string> = { running: "text-ring", ready: "text-warning", done: "text-success", failed: "text-destructive", idle: "text-muted-foreground" };

interface Props {
  state: DubbingQueueState;
  films: Film[];
  list: DubbingSummary[];
  disabled: boolean;
  onOpen: (id: string) => void;
  onFilm: (id: string) => void;
}

/** The videos that are made one after the other. */
export function DubQueuePanel({ state, films, list, disabled, onOpen, onFilm }: Props) {
  const { queue, progress } = state;
  const { items, active, stopped, current } = queue;
  if (items.length === 0) return null;
  const done = items.filter((item) => item.exported).length;
  const waiting = items.filter((item) => item.waitsForReview && item.leftOut === null).length;
  const left = hasWork(queue);
  const groups = grouped(items);
  return (
    <section aria-label="Hàng đợi" className="mb-8">
      <div className="mb-3 flex flex-wrap items-center gap-x-3 gap-y-2">
        <h2 className="text-lg">Hàng đợi</h2>
        <p className="text-muted-foreground mr-auto text-sm tabular-nums" role="status">
          {done}/{items.length} video đã xong{waiting > 0 && `, ${waiting} chờ bạn duyệt`}
        </p>
        {done > 0 && (
          <Button variant="ghost" size="sm" onClick={state.clearDone}>
            Bỏ video đã xong khỏi hàng
          </Button>
        )}
        {active && left ? (
          <Button variant="outline" size="sm" onClick={state.pause}>
            <PauseIcon weight="fill" /> Tạm dừng
          </Button>
        ) : (
          left && (
            <Button size="sm" disabled={current !== null} onClick={state.start}>
              {current !== null ? <SpinnerIcon className="animate-spin" /> : <PlayIcon weight="fill" />} {current !== null ? "Đang dừng…" : "Chạy tiếp"}
            </Button>
          )
        )}
      </div>
      {stopped && (
        <p role="alert" className="text-destructive mb-3 text-sm">
          Hàng đợi đã dừng: {stopped}
        </p>
      )}
      <ol className="grid gap-1.5">
        {groups.map(({ film, items }, index) => {
          const [item] = items;
          if (film !== null) {
            return (
              <DubQueueFilm
                key={film}
                name={films.find(({ id }) => id === film)?.name ?? item.film?.name ?? ""}
                rows={episodesOfFilm(film, list, queue, progress)}
                queued={items.length}
                disabled={disabled}
                isFirst={index === 0}
                isLast={index === groups.length - 1}
                onOpen={() => onFilm(film)}
                onMove={(by) => state.move(index, by)}
                onRemove={() => state.remove(...items.map(({ id }) => id))}
              />
            );
          }
          const { text, tone } = itemState(item, queue, progress);
          const running = tone === "running";
          const opens = canOpen(item, queue, progress) && !disabled;
          const share = running && progress?.id === item.id && progress.step ? progress.share : null;
          return (
            <li key={item.id} className={cn("bg-surface-elevated/70 rounded-xl border px-2.5 py-2", running && "border-ring/50")}>
              <div className="flex items-center gap-3">
                <span className="bg-muted text-muted-foreground relative grid aspect-video w-20 shrink-0 place-items-center overflow-hidden rounded-lg">
                  {item.picture ? <img src={fileUrl(item.picture)} alt="" className="absolute inset-0 size-full object-cover" /> : <FilmSlateIcon className="size-5" />}
                </span>
                <div className="min-w-0 flex-1">
                  <p className="truncate font-medium" title={item.title}>
                    {item.title}
                    {item.seconds !== null && <span className="text-muted-foreground ml-2 text-xs font-normal tabular-nums">{clock(item.seconds)}</span>}
                  </p>
                  <p className={cn("flex items-start gap-1.5 text-[0.8125rem] tabular-nums", TONES[tone])}>
                    {tone === "running" && <SpinnerIcon className="mt-0.5 size-3.5 shrink-0 animate-spin" aria-hidden />}
                    {tone === "done" && <CheckIcon weight="bold" className="mt-0.5 size-3.5 shrink-0" aria-hidden />}
                    {tone === "failed" && <WarningIcon weight="fill" className="mt-0.5 size-3.5 shrink-0" aria-hidden />}
                    <span className="min-w-0 [overflow-wrap:anywhere]">{text}</span>
                  </p>
                </div>
                {item.waitsForReview && item.leftOut === null && (
                  <Button variant="outline" size="sm" disabled={!opens} onClick={() => onOpen(item.id)} aria-label={`Duyệt ${item.title}`}>
                    Duyệt
                  </Button>
                )}
                {item.exported && (
                  <>
                    <Button variant="outline" size="sm" disabled={!opens} onClick={() => onOpen(item.id)} aria-label={`Mở ${item.title}`}>
                      Mở
                    </Button>
                    <Button variant="ghost" size="icon-sm" aria-label={`Mở thư mục của ${item.title}`} title="Mở thư mục" onClick={() => void showDubbedVideo(item.id).catch((e) => toast.error(errorMessage(e)))}>
                      <FolderOpenIcon />
                    </Button>
                  </>
                )}
                {item.leftOut !== null && (
                  <Button variant="outline" size="sm" onClick={() => state.retry(item.id)} aria-label={`Thử lại ${item.title}`}>
                    <ArrowClockwiseIcon /> Thử lại
                  </Button>
                )}
                <div className="flex shrink-0">
                  <Button variant="ghost" size="icon-sm" aria-label={`Đưa ${item.title} lên trước`} title="Lên trước" disabled={index === 0} onClick={() => state.move(index, -1)}>
                    <ArrowUpIcon />
                  </Button>
                  <Button variant="ghost" size="icon-sm" aria-label={`Đưa ${item.title} ra sau`} title="Ra sau" disabled={index === groups.length - 1} onClick={() => state.move(index, 1)}>
                    <ArrowDownIcon />
                  </Button>
                  <Button variant="ghost" size="icon-sm" aria-label={`Bỏ ${item.title} khỏi hàng đợi`} title="Bỏ khỏi hàng đợi. Phần đã làm vẫn còn trong “Đã làm”." onClick={() => state.remove(item.id)}>
                    <XIcon />
                  </Button>
                </div>
              </div>
              {share !== null && <StudioProgress value={share} label={`Tiến độ ${item.title}`} className="mt-2" />}
            </li>
          );
        })}
      </ol>
    </section>
  );
}
