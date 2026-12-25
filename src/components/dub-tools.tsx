import { WarningIcon } from "@phosphor-icons/react";
import { DubToolsInstall } from "@/components/dub-tools-install";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { fileSize } from "@/lib/format";

/** Shown until the tools and models for dubbing are installed. */
export function DubTools({ tools }: { tools: DubbingToolsState }) {
  const { status } = tools;
  if (!status) return null;
  const { totalBytes, doneBytes, missing, shortcoming } = status;
  return (
    <div className="h-full overflow-y-auto p-7">
      <h1 className="mb-4 text-2xl">VietSub và Thuyết Minh</h1>
      <div className="grid items-start gap-5 @min-[62rem]/screen:grid-cols-2">
        <section aria-label="Cài phần lồng tiếng" className="bg-background/40 grid gap-5 rounded-2xl border p-5">
          <p>
            Phần này cần thêm công cụ và mô hình, {fileSize(totalBytes)}. Chúng quá lớn để kèm trong bộ cài, nên chỉ tải khi bạn cần. Text to Speech và Speech to Text vẫn dùng được bình thường.
          </p>
          {shortcoming && (
            <p className="bg-accent text-accent-foreground flex gap-3 rounded-lg p-4">
              <WarningIcon weight="fill" className="text-ring mt-0.5 size-5 shrink-0" /> {shortcoming}
            </p>
          )}
          <DubToolsInstall label="Đang cài phần lồng tiếng" tools={tools} />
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
