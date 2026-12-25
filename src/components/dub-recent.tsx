import { BroomIcon, FilmSlateIcon, PencilSimpleIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useState } from "react";
import { DubDeleteDialog } from "@/components/dub-delete-dialog";
import { DubTrimDialog } from "@/components/dub-trim-dialog";
import { RenameDialog } from "@/components/rename-dialog";
import { Button } from "@/components/ui/button";
import { stateOf } from "@/lib/dub-state";
import { type DubbingSummary, fileUrl } from "@/lib/dubbing-api";
import { baseName, clock, fileSize } from "@/lib/format";

interface Props {
  list: DubbingSummary[];
  disabled: boolean;
  onOpen: (id: string) => void;
  onRemove: (id: string, withVideos: boolean) => void;
  onTrim: (id: string) => void;
  onRename: (id: string, name: string) => void;
}

/** Dubbings on this computer, finished or not. */
export function DubRecent({ list, disabled, onOpen, onRemove, onTrim, onRename }: Props) {
  const [deleting, setDeleting] = useState<DubbingSummary | null>(null);
  const [renaming, setRenaming] = useState<DubbingSummary | null>(null);
  const [trimming, setTrimming] = useState<DubbingSummary | null>(null);
  return (
    <section aria-label="Làm gần đây">
      <h2 className="mb-3 text-lg">Làm gần đây</h2>
      {list.length === 0 && <p className="text-muted-foreground text-sm">Video bạn lồng tiếng sẽ nằm ở đây, kể cả khi đang làm dở.</p>}
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(min(12rem,calc(50%-0.5rem)),1fr))] gap-4">
        {list.map((item) => (
          <li key={item.id} className="group relative">
            <button
              type="button"
              disabled={disabled || item.problem !== null}
              onClick={() => onOpen(item.id)}
              className="bg-surface-elevated/70 hover:bg-surface-elevated hover:border-ring/40 focus-visible:ring-ring/50 studio-surface block w-full cursor-pointer rounded-2xl border p-2 text-left transition-[transform,border-color,background-color,box-shadow] duration-200 outline-none hover:-translate-y-0.5 focus-visible:ring-3 disabled:cursor-not-allowed disabled:hover:translate-y-0"
            >
              <span className="bg-muted text-muted-foreground relative grid aspect-video place-items-center overflow-hidden rounded-xl">
                {item.picture ? (
                  <img
                    src={fileUrl(item.picture)}
                    alt=""
                    className="absolute inset-0 size-full object-cover transition-transform duration-300 ease-out group-hover:scale-[1.04]"
                  />
                ) : (
                  <FilmSlateIcon className="size-8" />
                )}
                {item.seconds !== null && (
                  <span className="absolute right-1.5 bottom-1.5 rounded-md bg-black/75 px-1.5 py-0.5 text-[0.7rem] font-medium text-white tabular-nums backdrop-blur-xs">
                    {clock(item.seconds)}
                  </span>
                )}
              </span>
              <span className="mt-2.5 block truncate px-1 font-medium">{item.title}</span>
              <span className="mt-0.5 flex items-center justify-between gap-2 px-1 pb-0.5 text-xs">
                <span
                  className={cn(
                    "truncate font-medium",
                    item.problem ? "text-destructive" : item.exported ? "text-success" : "text-ring",
                  )}
                >
                  {stateOf(item)}
                </span>
                <span className="text-muted-foreground shrink-0 tabular-nums">{fileSize(item.bytes)}</span>
              </span>
            </button>
            <div className="absolute top-3.5 right-3.5 flex gap-1 opacity-0 transition-opacity duration-150 group-hover:opacity-100 focus-within:opacity-100">
              {item.freeable > 0 && (
                <Button variant="secondary" size="icon-sm" className="shadow-sm" aria-label={`Dọn tệp nặng của ${item.title}`} title="Dọn tệp nặng" disabled={disabled} onClick={() => setTrimming(item)}>
                  <BroomIcon />
                </Button>
              )}
              {item.problem === null && (
                <Button variant="secondary" size="icon-sm" className="shadow-sm" aria-label={`Đổi tên ${item.title}`} title="Đổi tên" disabled={disabled} onClick={() => setRenaming(item)}>
                  <PencilSimpleIcon />
                </Button>
              )}
              <Button variant="secondary" size="icon-sm" className="shadow-sm" aria-label={`Xóa ${item.title}`} title="Xóa" disabled={disabled} onClick={() => setDeleting(item)}>
                <TrashIcon />
              </Button>
            </div>
          </li>
        ))}
      </ul>

      {deleting && (
        <DubDeleteDialog
          key={deleting.id}
          id={deleting.id}
          name={deleting.title}
          damaged={deleting.problem !== null}
          onClose={() => setDeleting(null)}
          onDelete={(withVideos) => onRemove(deleting.id, withVideos)}
        />
      )}
      {renaming && (
        <RenameDialog
          title="Đổi tên bản lồng tiếng"
          name={renaming.title}
          usual={baseName(renaming.video)}
          onClose={() => setRenaming(null)}
          onRename={(name) => onRename(renaming.id, name)}
        />
      )}
      {trimming && <DubTrimDialog name={trimming.title} bytes={trimming.freeable} onClose={() => setTrimming(null)} onTrim={() => onTrim(trimming.id)} />}
    </section>
  );
}
