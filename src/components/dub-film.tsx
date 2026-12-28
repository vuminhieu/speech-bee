import { ArrowLeftIcon, DotsThreeIcon, FilmSlateIcon, FolderOpenIcon, FoldersIcon, PencilSimpleIcon, TrashIcon } from "@phosphor-icons/react";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { FilePickButton } from "@/components/audio-file-picker";
import { DubDeleteDialog } from "@/components/dub-delete-dialog";
import { DubFilmBar } from "@/components/dub-film-bar";
import { DubFilmDelete, DubFilmUngroup } from "@/components/dub-film-delete";
import { DubFilmEpisodes } from "@/components/dub-film-episodes";
import { DubFilmOptions } from "@/components/dub-film-options";
import { DubRename } from "@/components/dub-rename";
import { VIDEO_EXTENSIONS } from "@/components/dub-setup";
import { DubTrimDialog } from "@/components/dub-trim-dialog";
import { FilterChips } from "@/components/filter-chips";
import { RenameDialog } from "@/components/rename-dialog";
import { SplitView } from "@/components/split-view";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import type { DubbingState } from "@/hooks/use-dubbing";
import type { DubbingQueueState } from "@/hooks/use-dubbing-queue";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import type { FilmsState } from "@/hooks/use-films";
import type { Voice } from "@/lib/api";
import { orderDubbingQueue } from "@/lib/dub-queue-api";
import { type DubbingSettings, showDubbedVideo } from "@/lib/dubbing-api";
import { type Film, showFilmFolder } from "@/lib/film-api";
import { countsOf, describeCounts, type EpisodeAction, type EpisodeGroup, type EpisodeMenu, episodesOfFilm, type EpisodeRow, groupOfEpisode, nextWaiting } from "@/lib/films";
import { errorMessage } from "@/lib/format";
import type { PaneSize } from "@/lib/pane-width";

const OPTIONS: PaneSize = { unit: "rem", usual: 23, min: 20, max: 32 };

const FILTERS: { id: EpisodeGroup | "all"; name: string }[] = [
  { id: "all", name: "Tất cả" },
  { id: "waiting", name: "Chờ duyệt" },
  { id: "doing", name: "Đang làm" },
  { id: "done", name: "Đã xong" },
];

interface Props {
  film: Film;
  /** An episode is open. The place in the list and the filter are kept meanwhile. */
  hidden: boolean;
  active: boolean;
  notice: ReactNode;
  films: FilmsState;
  dubbing: DubbingState;
  queue: DubbingQueueState;
  voices: Voice[];
  screenTools: DubbingToolsState;
  /** For a film whose options could not be read. */
  usualSettings: DubbingSettings;
  /** Videos or folders the user chose as more episodes. */
  onAdd: (paths: string[]) => void;
  onLeave: () => void;
}

type Asked = { kind: "rename" | "ungroup" | "deleteFilm" } | { kind: "number" | "trim" | "delete"; row: EpisodeRow };

/** All episodes of a film, and what new ones start with. */
export function DubFilm({ film, hidden, active, notice, films, dubbing, queue, voices, screenTools, usualSettings, onAdd, onLeave }: Props) {
  const [chosenFilter, setFilter] = useState<EpisodeGroup | "all">("all");
  const [asked, setAsked] = useState<Asked | null>(null);
  const title = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    // The button that led here is gone.
    if (active && !hidden) title.current?.focus();
  }, [hidden, active]);

  const rows = episodesOfFilm(film.id, dubbing.list, queue.queue, queue.progress);
  const counts = countsOf(rows);
  const filters = FILTERS.filter(({ id }) => counts[id] > 0);
  const filter = counts[chosenFilter] > 0 ? chosenFilter : "all";
  const waiting = nextWaiting(rows);
  const exported = rows.filter((row) => row.state === "done").length;
  const sample = rows.find((row) => row.summary.problem === null)?.summary;
  const close = () => setAsked(null);
  const tell = (work: Promise<unknown>) => void work.catch((e) => toast.error(errorMessage(e)));

  const act = (action: EpisodeAction, row: EpisodeRow) => {
    if (action === "retry") queue.retry(row.id);
    else void dubbing.open(row.id);
  };
  const choose = (entry: EpisodeMenu, row: EpisodeRow) => {
    if (entry === "first") tell(orderDubbingQueue([row.id, ...queue.queue.items.flatMap(({ id }) => (id === row.id ? [] : [id]))]));
    else if (entry === "leave") queue.remove(row.id);
    else if (entry === "folder") tell(showDubbedVideo(row.id));
    else setAsked({ kind: entry, row });
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col" hidden={hidden}>
      <header className="flex min-h-19 items-center gap-2 px-7 pt-6 pb-4">
        <Button variant="ghost" size="icon" aria-label="Về trang đầu" title="Về trang đầu" onClick={onLeave}>
          <ArrowLeftIcon />
        </Button>
        <h1 ref={title} tabIndex={-1} className="truncate text-2xl outline-none" title={film.name}>
          {film.name}
        </h1>
        <Button variant="ghost" size="icon" aria-label="Đổi tên phim" title="Đổi tên phim" onClick={() => setAsked({ kind: "rename" })}>
          <PencilSimpleIcon />
        </Button>
        <div className="ml-auto flex shrink-0 items-center gap-2">
          <Button variant="outline" size="lg" disabled={exported === 0} title={exported === 0 ? "Chưa có video nào được ghi ra" : film.folder} onClick={() => tell(showFilmFolder(film.id))}>
            <FolderOpenIcon /> Mở thư mục
          </Button>
          <FilePickButton active={active && !hidden && asked === null} icon={FilmSlateIcon} extensions={VIDEO_EXTENSIONS} fileKind="Video" label="Thêm tập" onPick={(path) => onAdd([path])} onPickMany={onAdd} />
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" size="icon" aria-label="Thêm thao tác cho phim">
                <DotsThreeIcon weight="bold" />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent>
              {rows.length > 0 && (
                <DropdownMenuItem onSelect={() => setAsked({ kind: "ungroup" })}>
                  <FoldersIcon /> Bỏ nhóm phim
                </DropdownMenuItem>
              )}
              <DropdownMenuItem destructive onSelect={() => setAsked({ kind: "deleteFilm" })}>
                <TrashIcon /> Xóa phim
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </header>
      {notice}
      <div className="animate-scene-enter min-h-0 flex-1">
        <SplitView
          id="film"
          label="Tùy chọn chung của phim"
          narrow="keep"
          size={OPTIONS}
          side={
            <DubFilmOptions
              film={film}
              settings={film.settings ?? usualSettings}
              voices={voices}
              screenTools={screenTools}
              sample={sample && !hidden ? { video: sample.video, seconds: sample.seconds ?? 600 } : null}
              episodes={rows.map((row) => row.id + row.state).join()}
              onChange={(settings) => films.change(film.id, settings)}
              settled={() => films.settled(film.id)}
              onMove={(folder) => void films.move(film.id, folder)}
            />
          }
        >
          <div className="h-full overflow-y-auto pt-1 pr-7 pb-7 pl-7">
            <p className="text-muted-foreground mb-2.5 tabular-nums" role="status">
              {describeCounts(rows)}
            </p>
            <DubFilmBar rows={rows} className="mb-5" />
            {waiting && (
              <section aria-label="Chờ bạn duyệt" className="bg-warning-soft mb-5 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-2xl p-3.5 pl-4">
                <div className="mr-auto min-w-0">
                  <p className="font-medium">{counts.waiting} tập chờ bạn duyệt</p>
                  <p className="text-warning text-sm">Bắt đầu từ tập {waiting.episode}.</p>
                </div>
                <Button size="lg" onClick={() => void dubbing.open(waiting.id)}>
                  Duyệt từ tập {waiting.episode}
                </Button>
              </section>
            )}
            {queue.queue.stopped && (
              <p role="alert" className="text-destructive mb-4 text-sm">
                Hàng đợi đã dừng: {queue.queue.stopped}
              </p>
            )}
            {filters.length > 2 && (
              <div className="mb-3">
                <FilterChips filters={filters} counts={counts} value={filter} onChange={setFilter} />
              </div>
            )}
            {rows.length === 0 ? (
              <p className="text-muted-foreground">Phim chưa có tập nào. Bấm “Thêm tập”, hoặc kéo video vào cửa sổ. Tùy chọn chung vẫn được giữ.</p>
            ) : (
              <DubFilmEpisodes rows={filter === "all" ? rows : rows.filter((row) => groupOfEpisode(row) === filter)} onAction={act} onMenu={choose} />
            )}
          </div>
        </SplitView>
      </div>

      {asked?.kind === "rename" && (
        <RenameDialog
          title="Đổi tên phim"
          name={film.name}
          effect={`Tập ghi từ bây giờ dùng tên mới.${exported > 0 ? ` Video đã xuất của ${exported} tập giữ tên cũ.` : ""}`}
          onClose={close}
          onRename={(name) => void films.rename(film.id, name)}
        />
      )}
      {asked?.kind === "ungroup" && <DubFilmUngroup name={film.name} episodes={rows.length} onClose={close} onUngroup={() => void films.ungroup(film.id)} />}
      {asked?.kind === "deleteFilm" && <DubFilmDelete name={film.name} episodes={rows.length} exported={exported} onClose={close} onDelete={(withVideos) => void films.remove(film.id, withVideos)} />}
      {asked?.kind === "number" && <DubRename dubbing={asked.row.summary} onClose={close} onRename={() => {}} onChanged={() => void dubbing.reload()} />}
      {asked?.kind === "trim" && <DubTrimDialog name={asked.row.summary.title} bytes={asked.row.summary.freeable} onClose={close} onTrim={() => void dubbing.trim(asked.row.id)} />}
      {asked?.kind === "delete" && (
        <DubDeleteDialog key={asked.row.id} id={asked.row.id} name={asked.row.summary.title} damaged={asked.row.state === "broken"} onClose={close} onDelete={(withVideos) => void dubbing.remove(asked.row.id, withVideos)} />
      )}
    </div>
  );
}
