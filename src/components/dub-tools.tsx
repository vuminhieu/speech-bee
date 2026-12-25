import { DownloadSimpleIcon, WarningIcon } from "@phosphor-icons/react";
import { StudioProgress } from "@/components/motion-primitives";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { fileSize, percent } from "@/lib/format";
import { roughDuration } from "@/lib/speech-estimate";

/** Shown until the tools and models for dubbing are installed. */
export function DubTools({ tools: { status, progress, secondsLeft, error, install, stop } }: { tools: DubbingToolsState }) {
  if (!status) return null;
  const { totalBytes, doneBytes, missing, shortcoming } = status;
  const share = progress && progress.doneBytes / progress.totalBytes;
  return (
    <div className="h-full overflow-y-auto p-7">
      <h1 className="mb-4 text-2xl">Lồng tiếng video</h1>
      <div className="grid items-start gap-5 @min-[62rem]/screen:grid-cols-2">
        <section aria-label="Cài phần lồng tiếng" className="bg-background/40 grid gap-5 rounded-2xl border p-5">
          <p>
            Phần này cần thêm công cụ và mô hình, {fileSize(totalBytes)}. Chúng quá lớn để kèm trong bộ cài, nên chỉ tải khi bạn cần. Đọc văn bản và chép lời vẫn dùng được bình thường.
          </p>
          {shortcoming && (
            <p className="bg-accent text-accent-foreground flex gap-3 rounded-lg p-4">
              <WarningIcon weight="fill" className="text-ring mt-0.5 size-5 shrink-0" /> {shortcoming}
            </p>
          )}
          {error && <TaskError message={error} />}
          {progress && share !== null ? (
            <div className="flex items-center gap-4">
              <div className="flex-1">
                <p className="mb-2 tabular-nums">
                  {/* The last file is unpacked or put in place after its last byte. */}
                  {share >= 1 ? "Đang hoàn tất…" : `Đã tải ${fileSize(progress.doneBytes)} trên ${fileSize(progress.totalBytes)}, ${percent(share)}%`}
                  {share < 1 && secondsLeft !== null && `, còn ${roughDuration(secondsLeft)}`}
                </p>
                <StudioProgress value={share} label="Đang cài phần lồng tiếng" />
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
          <p className="text-muted-foreground text-sm">Còn thiếu: {missing.join("; ")}. Tải từ GitHub, Hugging Face và PyPI; video của bạn không được gửi đi.</p>
        </section>
        <section className="bg-background/40 rounded-2xl border p-5">
          <h2 className="mb-2 text-lg">Cách cài</h2>
          <ol className="list-decimal space-y-1.5 pl-5">
            <li>Ổ đĩa đang cài Speech Bee cần trống khoảng {fileSize(totalBytes - doneBytes + 5 * 2 ** 30)}.</li>
            <li>Bấm nút tải. Ứng dụng tự tải, kiểm tra và cài.</li>
            <li>Để Speech Bee mở cho tới khi xong. Nếu mất mạng hoặc phải tắt máy, lần sau bấm lại là tải tiếp.</li>
          </ol>
        </section>
      </div>
    </div>
  );
}
