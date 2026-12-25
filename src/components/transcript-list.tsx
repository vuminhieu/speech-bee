import { PencilSimpleIcon, TrashIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { RenameDialog } from "@/components/rename-dialog";
import { Button } from "@/components/ui/button";
import { type ListedTranscript, titleOf, type Transcripts } from "@/hooks/use-transcripts";
import { baseName, clock, shortTime } from "@/lib/format";

/** Earlier transcripts, to be opened again. */
export function TranscriptList({ transcripts, onOpen }: { transcripts: Transcripts; onOpen: (id: string) => void }) {
  const { entries, total, notice, remove, rename, showMore } = transcripts;
  const [renaming, setRenaming] = useState<ListedTranscript | null>(null);
  return (
    <section aria-label="Đã chép gần đây" className="flex min-h-0 flex-1 flex-col">
      <h2 className="mb-2 text-base">
        Đã chép gần đây {total > 0 && <span className="text-muted-foreground font-normal">({total})</span>}
      </h2>
      {notice && <p className="text-destructive mb-2 text-sm">{notice}</p>}
      {entries.length === 0 && <p className="text-muted-foreground">Lời chép sẽ hiện ở đây, chia theo mốc thời gian.</p>}
      <ul className="min-h-0 flex-1 overflow-y-auto pr-2 pb-4">
        {entries.map((entry) => {
          const name = titleOf(entry);
          const time = shortTime(entry.createdAt);
          return (
            <li key={entry.id} className="hover:bg-muted flex items-center rounded-lg">
              <button
                type="button"
                aria-label={`Mở bản chép ${name}, ${time}`}
                onClick={() => onOpen(entry.id)}
                className="focus-visible:ring-ring/50 flex min-w-0 flex-1 cursor-pointer items-center gap-5 rounded-lg px-3 py-2 text-left outline-none focus-visible:ring-3 focus-visible:ring-inset"
              >
                <span className="min-w-0 flex-1">
                  <span className="block truncate font-medium" title={entry.path}>
                    {name}
                  </span>
                  <span className="text-muted-foreground block truncate text-sm">{entry.excerpt || "Không nghe thấy lời nói"}</span>
                </span>
                <span className="text-muted-foreground w-32 shrink-0 text-right text-sm tabular-nums">
                  {time}
                  <span className="block">
                    dài {clock(entry.audioSeconds)}
                    {entry.unsaved && ", chưa lưu"}
                  </span>
                </span>
              </button>
              <Button variant="ghost" size="icon" aria-label={`Đổi tên bản chép ${name}, ${time}`} title="Đổi tên" onClick={() => setRenaming(entry)}>
                <PencilSimpleIcon />
              </Button>
              <Button variant="ghost" size="icon" aria-label={`Xóa bản chép ${name}, ${time}`} title="Xóa bản chép, giữ tệp gốc" onClick={() => remove(entry)}>
                <TrashIcon />
              </Button>
            </li>
          );
        })}
        {total > entries.length && entries.length > 0 && (
          <li>
            <Button variant="ghost" size="sm" onClick={showMore}>
              Hiện thêm
            </Button>
          </li>
        )}
      </ul>
      {renaming && (
        <RenameDialog
          title="Đổi tên bản chép"
          name={renaming.name ?? ""}
          usual={baseName(renaming.path)}
          onClose={() => setRenaming(null)}
          onRename={(name) => void rename(renaming.id, name)}
        />
      )}
    </section>
  );
}
