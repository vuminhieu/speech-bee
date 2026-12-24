import { BroomIcon, FilmSlateIcon, TrashIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useState } from "react";
import { DubDeleteDialog } from "@/components/dub-delete-dialog";
import { DubTrimDialog } from "@/components/dub-trim-dialog";
import { Button } from "@/components/ui/button";
import { stateOf } from "@/lib/dub-state";
import { type DubbingSummary, fileUrl } from "@/lib/dubbing-api";
import { baseName, clock, fileSize } from "@/lib/format";

const nameOf = (item: DubbingSummary) => (item.video ? baseName(item.video) : item.id);

interface Props {
  list: DubbingSummary[];
  disabled: boolean;
  onOpen: (id: string) => void;
  onRemove: (id: string, withVideos: boolean) => void;
  onTrim: (id: string) => void;
}

/** Dubbings on this computer, finished or not. */
export function DubRecent({ list, disabled, onOpen, onRemove, onTrim }: Props) {
  const [deleting, setDeleting] = useState<DubbingSummary | null>(null);
  const [trimming, setTrimming] = useState<DubbingSummary | null>(null);
  return (
    <section aria-label="Làm gần đây">
      <h2 className="mb-3 text-lg">Làm gần đây</h2>
      {list.length === 0 && <p className="text-muted-foreground text-sm">Video bạn lồng tiếng sẽ nằm ở đây, kể cả khi đang làm dở.</p>}
      <ul className="grid grid-cols-[repeat(auto-fill,minmax(11rem,1fr))] gap-4">
        {list.map((item) => (
          <li key={item.id} className="group relative">
            <button
              type="button"
              disabled={disabled || item.problem !== null}
              onClick={() => onOpen(item.id)}
              className="focus-visible:ring-ring/50 block w-full rounded-lg text-left outline-none focus-visible:ring-3"
            >
              <span className="bg-muted text-muted-foreground relative grid aspect-video place-items-center overflow-hidden rounded-lg">
                {item.picture ? <img src={fileUrl(item.picture)} alt="" className="absolute inset-0 size-full object-cover" /> : <FilmSlateIcon className="size-8" />}
                {item.seconds !== null && (
                  <span className="absolute right-1.5 bottom-1.5 rounded bg-black/70 px-1.5 py-0.5 text-xs text-white tabular-nums">{clock(item.seconds)}</span>
                )}
              </span>
              <span className="mt-2 block truncate font-medium">{nameOf(item)}</span>
              <span className={cn("block text-sm break-words", item.problem ? "text-destructive" : item.exported ? "text-muted-foreground" : "text-ring")}>
                {stateOf(item)}
              </span>
              <span className="text-muted-foreground block text-sm">{fileSize(item.bytes)}</span>
            </button>
            <div className="absolute top-1.5 right-1.5 flex gap-1.5 opacity-0 group-hover:opacity-100 focus-within:opacity-100">
              {item.freeable > 0 && (
                <Button variant="secondary" size="icon-sm" aria-label={`Dọn tệp nặng của ${nameOf(item)}`} title="Dọn tệp nặng" disabled={disabled} onClick={() => setTrimming(item)}>
                  <BroomIcon />
                </Button>
              )}
              <Button variant="secondary" size="icon-sm" aria-label={`Xóa ${nameOf(item)}`} title="Xóa" disabled={disabled} onClick={() => setDeleting(item)}>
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
          name={nameOf(deleting)}
          damaged={deleting.problem !== null}
          onClose={() => setDeleting(null)}
          onDelete={(withVideos) => onRemove(deleting.id, withVideos)}
        />
      )}
      {trimming && <DubTrimDialog name={nameOf(trimming)} bytes={trimming.freeable} onClose={() => setTrimming(null)} onTrim={() => onTrim(trimming.id)} />}
    </section>
  );
}
