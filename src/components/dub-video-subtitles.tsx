import { DubToolsInstall } from "@/components/dub-tools-install";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { fileSize } from "@/lib/format";

/** What reads subtitles in the picture. Shows nothing once it is installed. */
export function DubScreenTools({ tools }: { tools: DubbingToolsState }) {
  if (!tools.status) return tools.error && <p className="text-destructive text-sm">{tools.error}</p>;
  if (!tools.needed) return null;
  return (
    <div className="bg-accent/50 grid gap-3 rounded-lg p-4">
      <p>Cần tải thêm mô hình đọc phụ đề trong hình, {fileSize(tools.status.totalBytes)}. Chỉ tải một lần.</p>
      <DubToolsInstall label="Đang tải mô hình đọc phụ đề" tools={tools} />
    </div>
  );
}
