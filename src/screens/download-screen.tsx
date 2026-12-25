import { ArrowsClockwiseIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useEffect } from "react";
import { DownloadForm } from "@/components/download-form";
import { DownloadRow } from "@/components/download-row";
import { Button } from "@/components/ui/button";
import { useDownloads } from "@/hooks/use-downloads";
import { percent } from "@/lib/format";

interface Props {
  /** How far everything that runs is, 0 to 100, or null when nothing does. */
  onPercent: (percent: number | null) => void;
  /** Takes a finished video to the dubbing screen. Null while another one is being dubbed. */
  onDub: ((path: string) => void) | null;
  /** Another number whenever videos may have been deleted on another screen. */
  changes: number;
}

export function DownloadScreen({ onPercent, onDub, changes }: Props) {
  const downloads = useDownloads();
  const { tools, list, active, share, updating, reload } = downloads;
  useEffect(() => {
    if (changes > 0) void reload();
  }, [changes, reload]);
  const done = share === null ? null : percent(share);
  useEffect(() => onPercent(done), [onPercent, done]);

  if (tools?.missing.length) {
    return (
      <div className="p-7">
        <h1 className="mb-4 text-2xl">Tải video</h1>
        <p className="mb-3 max-w-[65ch]">Cần cài thêm công cụ, khoảng 300 MB. Chạy lệnh này trong thư mục dự án:</p>
        <code className="selectable bg-muted mb-4 block w-fit rounded-lg px-3 py-2">npm run download-video-tools</code>
        <p className="text-muted-foreground mb-4 max-w-[65ch] text-sm">Còn thiếu: {tools.missing.join("; ")}.</p>
        <Button variant="outline" onClick={() => void downloads.reload()}>
          Kiểm tra lại
        </Button>
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col">
      <header className="flex min-h-19 items-center gap-3 px-7 pt-6 pb-4">
        <h1 className="mr-auto text-2xl">Tải video</h1>
        {tools?.version && (
          <>
            <span className="text-muted-foreground text-sm tabular-nums">Bộ tải {tools.version}</span>
            <Button
              variant="outline"
              disabled={updating || share !== null}
              title="YouTube và X hay thay đổi. Hãy cập nhật khi video tải bị lỗi."
              onClick={() => void downloads.updateTools()}
            >
              <ArrowsClockwiseIcon className={cn(updating && "animate-spin")} /> {updating ? "Đang cập nhật…" : "Cập nhật bộ tải"}
            </Button>
          </>
        )}
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto px-7 pt-1 pb-7">
        <DownloadForm folder={downloads.folder} onAdd={downloads.add} onChooseFolder={() => void downloads.chooseFolder()} />
        <section aria-label="Danh sách video">
          <h2 className="mb-1 text-lg">Danh sách video</h2>
          {list.length === 0 ? (
            <p className="text-muted-foreground text-sm">Video bạn tải sẽ nằm ở đây, kể cả khi đang tải dở.</p>
          ) : (
            <ul>
              {list.map((download) => (
                <DownloadRow
                  key={download.id}
                  download={download}
                  active={active[download.id] ?? null}
                  onStart={() => void downloads.start(download.id)}
                  onStop={() => downloads.stop(download.id)}
                  onRemove={() => void downloads.remove(download.id)}
                  onDelete={() => void downloads.deleteVideos(download.id)}
                  onDub={onDub}
                />
              ))}
            </ul>
          )}
        </section>
      </div>
    </div>
  );
}
