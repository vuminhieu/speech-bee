import { DubToolsInstall } from "@/components/dub-tools-install";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { fileSize } from "@/lib/format";

/** What only Chinese videos need. Shows nothing once it is installed. */
export function DubChineseTools({ tools }: { tools: DubbingToolsState }) {
  // It could not be found out: then the message is all there is.
  if (!tools.status) return tools.error && <p className="text-destructive text-sm">{tools.error}</p>;
  if (!tools.needed) return null;
  return (
    <div className="bg-accent/50 grid gap-3 rounded-lg p-4">
      <p>Tiếng Trung cần tải thêm mô hình nghe, {fileSize(tools.status.totalBytes)}. Chỉ tải một lần.</p>
      <DubToolsInstall label="Đang tải mô hình tiếng Trung" tools={tools} />
    </div>
  );
}
