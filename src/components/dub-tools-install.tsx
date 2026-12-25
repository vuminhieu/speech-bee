import { DownloadSimpleIcon } from "@phosphor-icons/react";
import { StudioProgress } from "@/components/motion-primitives";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { fileSize, percent } from "@/lib/format";
import { roughDuration } from "@/lib/speech-estimate";

/** The button that installs what is missing, and how far that is. */
export function DubToolsInstall({ label, tools: { status, progress, secondsLeft, error, install, stop } }: { label: string; tools: DubbingToolsState }) {
  if (!status) return null;
  const { totalBytes, doneBytes } = status;
  const share = progress && progress.doneBytes / progress.totalBytes;
  return (
    <>
      {error && <TaskError message={error} />}
      {progress && share !== null ? (
        <div className="flex items-center gap-4">
          <div className="flex-1">
            <p className="mb-2 tabular-nums">
              {/* The last file is unpacked or put in place after its last byte. */}
              {share >= 1 ? "Đang hoàn tất…" : `Đã tải ${fileSize(progress.doneBytes)} trên ${fileSize(progress.totalBytes)}, ${percent(share)}%`}
              {share < 1 && secondsLeft !== null && `, còn ${roughDuration(secondsLeft)}`}
            </p>
            <StudioProgress value={share} label={label} />
          </div>
          <Button variant="outline" onClick={stop}>
            Tạm dừng
          </Button>
        </div>
      ) : (
        <Button size="lg" className="w-fit" onClick={() => void install()}>
          <DownloadSimpleIcon /> {doneBytes > 0 ? `Tải tiếp (còn ${fileSize(totalBytes - doneBytes)})` : `Tải và cài (${fileSize(totalBytes)})`}
        </Button>
      )}
    </>
  );
}
