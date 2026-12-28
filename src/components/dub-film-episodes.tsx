import { ArrowClockwiseIcon, ArrowLineUpIcon, BroomIcon, DotsThreeIcon, FilmSlateIcon, FolderOpenIcon, HashIcon, type Icon, SpinnerIcon, TrashIcon, WarningIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { StudioProgress } from "@/components/motion-primitives";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { fileUrl } from "@/lib/dubbing-api";
import type { EpisodeAction, EpisodeMenu, EpisodeRow, EpisodeState } from "@/lib/films";
import { clock } from "@/lib/format";

const TONES: Record<EpisodeState, string> = {
  waiting: "bg-warning-soft text-warning",
  done: "bg-success-soft text-success",
  running: "bg-accent text-accent-foreground",
  queued: "bg-muted text-muted-foreground",
  open: "bg-muted text-muted-foreground",
  failed: "text-destructive",
  broken: "text-destructive",
};
const ACTIONS: Record<EpisodeAction, string> = { review: "Duyệt", open: "Mở", retry: "Thử lại", goOn: "Làm tiếp" };
const MENU: Record<EpisodeMenu, { name: string; icon: Icon }> = {
  first: { name: "Làm trước", icon: ArrowLineUpIcon },
  leave: { name: "Bỏ khỏi hàng đợi", icon: XIcon },
  folder: { name: "Mở thư mục", icon: FolderOpenIcon },
  number: { name: "Đổi số tập", icon: HashIcon },
  trim: { name: "Dọn tệp nặng", icon: BroomIcon },
  delete: { name: "Xóa", icon: TrashIcon },
};

interface Props {
  rows: EpisodeRow[];
  onAction: (action: EpisodeAction, row: EpisodeRow) => void;
  onMenu: (entry: EpisodeMenu, row: EpisodeRow) => void;
}

/** One line for each episode, with the one thing to do next. */
export function DubFilmEpisodes({ rows, onAction, onMenu }: Props) {
  return (
    <ol>
      {rows.map((row) => {
        const { summary, state, action } = row;
        const isBad = state === "failed" || state === "broken";
        return (
          <li key={row.id} className="hover:bg-muted/50 flex items-center gap-3.5 rounded-xl px-2 py-1.5">
            <span className="bg-muted text-muted-foreground relative grid aspect-video w-19 shrink-0 place-items-center overflow-hidden rounded-lg">
              {summary.picture ? <img src={fileUrl(summary.picture)} alt="" className="absolute inset-0 size-full object-cover" /> : <FilmSlateIcon className="size-5" />}
            </span>
            <div className="min-w-0 flex-1">
              <p className="flex flex-wrap items-center gap-x-2.5 gap-y-1" title={summary.video}>
                <span className="font-semibold tabular-nums">Tập {row.episode}</span>
                {summary.seconds !== null && <span className="text-muted-foreground text-xs tabular-nums">{clock(summary.seconds)}</span>}
                <span className={cn("flex min-w-0 items-center gap-1.5 text-[0.8125rem] tabular-nums", !isBad && "rounded-full px-2.5 py-0.5 font-medium", TONES[row.warns ? "waiting" : state])}>
                  {state === "running" && <SpinnerIcon className="size-3.5 shrink-0 animate-spin" aria-hidden />}
                  {isBad && <WarningIcon weight="fill" className="size-3.5 shrink-0" aria-hidden />}
                  <span className="min-w-0 [overflow-wrap:anywhere]">{row.text}</span>
                </span>
              </p>
              {row.share !== null && <StudioProgress value={row.share} label={`Tiến độ tập ${row.episode}`} className="mt-1.5" />}
            </div>
            {action && (
              <Button variant="outline" size="sm" aria-label={`${ACTIONS[action]} tập ${row.episode}`} onClick={() => onAction(action, row)}>
                {action === "retry" && <ArrowClockwiseIcon />} {ACTIONS[action]}
              </Button>
            )}
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button variant="ghost" size="icon-sm" aria-label={`Thêm thao tác cho tập ${row.episode}`}>
                  <DotsThreeIcon weight="bold" />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent>
                {row.menu.map((entry) => {
                  const { name, icon: EntryIcon } = MENU[entry];
                  return (
                    <DropdownMenuItem key={entry} destructive={entry === "delete"} onSelect={() => onMenu(entry, row)}>
                      <EntryIcon /> {name}
                    </DropdownMenuItem>
                  );
                })}
              </DropdownMenuContent>
            </DropdownMenu>
          </li>
        );
      })}
    </ol>
  );
}
