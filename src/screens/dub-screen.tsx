import { useEffect, useState } from "react";
import { ArrowLeftIcon, PencilSimpleIcon, PlayIcon } from "@phosphor-icons/react";
import { AudioFilePicker } from "@/components/audio-file-picker";
import { DubDone } from "@/components/dub-done";
import { DubEditor } from "@/components/dub-editor";
import { DubProgress } from "@/components/dub-progress";
import { DubSetup, VIDEO_EXTENSIONS } from "@/components/dub-setup";
import { RenameDialog } from "@/components/rename-dialog";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { useDubbing } from "@/hooks/use-dubbing";
import type { Voices } from "@/hooks/use-voices";
import { baseName, percent } from "@/lib/format";

interface Props {
  active: boolean;
  voices: Voices;
  /** How far the running work is, 0 to 100, or null when nothing runs. */
  onPercent: (percent: number | null) => void;
  /** Whether the open dubbing waits for the user to approve its translation. */
  onWaiting: (waiting: boolean) => void;
  /** A video chosen on another screen, or null. */
  given: string | null;
  /** The given video is shown now. */
  onTaken: () => void;
  /** Another number whenever another screen may have deleted dubbings or changed how words are read. */
  changes: number;
}

export function DubScreen({ active, voices, onPercent, onWaiting, given, onTaken, changes }: Props) {
  const dubbing = useDubbing();
  /** Where the editor puts its buttons, next to the title. */
  const [actions, setActions] = useState<HTMLElement | null>(null);
  const [renaming, setRenaming] = useState(false);
  /** Kept here because the form is gone while a dubbing is open. Not saved: forgetting it switched off would skip a review. */
  const [stopForReview, setStopForReview] = useState(true);
  const { missing, current, running, finished, error } = dubbing;
  const done = running ? percent(running.progress?.share ?? 0) : null;
  useEffect(() => onPercent(done), [onPercent, done]);
  const waiting = running === null && current !== null && current.waitsForReview;
  useEffect(() => onWaiting(waiting), [onWaiting, waiting]);
  const { refresh } = dubbing;
  useEffect(() => {
    if (changes > 0) void refresh();
  }, [changes, refresh]);
  // Another project may be open. It is saved, and makes room for the given video.
  const { close } = dubbing;
  const inTheWay = given !== null && current !== null && running === null;
  useEffect(() => {
    if (inTheWay) void close();
  }, [inTheWay]);
  const resting = running === null && !finished;
  // Before the translation is finished there is nothing to correct yet.
  const unfinished = current !== null && (current.nextStep === "listen" || current.nextStep === "translate");

  if (missing?.length) {
    return (
      <div className="p-7">
        <h1 className="mb-4 text-2xl">Lồng tiếng video</h1>
        <p className="mb-3 max-w-[65ch]">Cần cài thêm công cụ và mô hình, khoảng 14 GB. Chạy lệnh này trong thư mục dự án:</p>
        <code className="selectable bg-muted mb-4 block w-fit rounded-lg px-3 py-2">npm run download-dubbing</code>
        <p className="text-muted-foreground mb-4 max-w-[65ch] text-sm">Còn thiếu: {missing.join("; ")}.</p>
        <Button variant="outline" onClick={() => void dubbing.reload()}>
          Kiểm tra lại
        </Button>
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col">
      <header className="flex min-h-19 items-center gap-2 px-7 pt-6 pb-4">
        {current && !running && (
          <Button variant="ghost" size="icon" aria-label="Về danh sách video" onClick={() => void dubbing.close()}>
            <ArrowLeftIcon />
          </Button>
        )}
        <h1 className="truncate text-2xl">{current ? current.title : "Lồng tiếng video"}</h1>
        {current && resting && (
          <Button variant="ghost" size="icon" aria-label="Đổi tên bản lồng tiếng" title="Đổi tên" onClick={() => setRenaming(true)}>
            <PencilSimpleIcon />
          </Button>
        )}
        {current && resting && renaming && (
          <RenameDialog
            title="Đổi tên bản lồng tiếng"
            name={current.title}
            usual={baseName(current.video)}
            onClose={() => setRenaming(false)}
            onRename={(name) => void dubbing.rename(current.id, name)}
          />
        )}
        <div ref={setActions} hidden={!resting} className="ml-auto flex shrink-0 gap-2" />
      </header>

      {error && !running && (
        <div className="px-7 pb-4">
          <TaskError message={error} />
        </div>
      )}
      {running && <DubProgress running={running} picture={current?.picture ?? null} onCancel={dubbing.cancel} />}
      {!running && finished && current && <DubDone project={current} onEdit={dubbing.edit} onExport={(burn) => void dubbing.exportVideo(current.id, burn)} />}
      {resting && current && !current.videoFound && (
        <div className="grid gap-2 px-7 pb-4">
          <p className="selectable text-destructive">Không tìm thấy video gốc tại {current.video}. Hãy chỉ lại nơi đang để nó.</p>
          <AudioFilePicker
            active={active}
            label="Chọn lại video gốc"
            hint="Lời đã sửa vẫn được giữ"
            extensions={VIDEO_EXTENSIONS}
            fileKind="Video"
            onPick={(path) => void dubbing.moveVideo(current.id, path)}
          />
        </div>
      )}
      {!running && !current && <DubSetup active={active} dubbing={dubbing} voices={voices} given={given} onTaken={onTaken} stopForReview={stopForReview} onStopForReview={setStopForReview} />}
      {!running && current && unfinished && current.videoFound && (
        <div className="px-7">
          <p className="mb-4">{current.nextStep === "listen" ? "Video này chưa được chép lời." : "Bản dịch chưa xong."} Phần đã làm vẫn được giữ.</p>
          <Button size="lg" onClick={() => void dubbing.run(current.id)}>
            <PlayIcon weight="fill" /> Làm tiếp
          </Button>
        </div>
      )}
      {current && !unfinished && (
        // Stays there while it works, so that the place in the table and all choices are kept.
        <div className="min-h-0 flex-1" hidden={!resting}>
          <DubEditor key={current.id} actions={actions} project={current} dubbing={dubbing} voices={voices.voices} />
        </div>
      )}
    </div>
  );
}
