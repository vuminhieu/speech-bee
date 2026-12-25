import { ArrowsClockwiseIcon, FilePlusIcon } from "@phosphor-icons/react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import type { Voice } from "@/lib/api";
import { hasSubtitles, hasVoice, voiceLeft, voiceSeconds } from "@/lib/dub-result";
import type { Dubbing } from "@/lib/dubbing-api";
import { fileName } from "@/lib/format";
import { roughDuration } from "@/lib/speech-estimate";

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  project: Dubbing;
  voices: Voice[];
  /** True to write over the last video. */
  onRemake: (replace: boolean) => void;
}

/** Makes the finished video again with what was changed since, and asks what becomes of the last one. */
export function DubRemake({ open, onOpenChange, project, voices, onRemake }: Props) {
  const { adds, exported, lastVideo, lastVideoFits } = project;
  const left = voiceLeft(project, adds);
  const noVoice = left !== null && !voices.some((voice) => voice.id === project.voice);
  const isAll = left?.share === 1;
  const time = roughDuration((left?.share ?? 0) * voiceSeconds(project.source?.seconds ?? 0));
  const draws = hasSubtitles(adds) && project.burnSubtitles;
  const work = noVoice
    ? "Giọng đọc của video này không còn. Hãy mở “Tùy chọn” và chọn giọng khác."
    : exported
      ? "Chưa có gì khác với video đã lưu. Hãy sửa lời trước."
      : left
        ? `AI đọc lại ${isAll ? "mọi câu" : `${left.lines.toLocaleString("vi-VN")} câu`}, mất ${time}, rồi ghi video mới. ${
            isAll ? "" : project.outdatedWords ? "Câu có từ vừa đổi cách đọc cũng được đọc lại." : "Các câu khác giữ giọng đã có."
          }`
        : !hasVoice(adds)
          ? `Ghi phụ đề mới vào video${draws ? ", hình phải nén lại nên lâu hơn" : ""}.`
          : project.outdatedWords && project.finished.includes("read")
            ? "Cách đọc của vài từ đã đổi, giọng đã có vẫn đọc theo cách cũ. Muốn đọc lại, hãy đóng khung này rồi bấm “Đọc lại câu bị đổi” dưới video."
            : "Các câu đều đã có giọng, chỉ cần ghép tiếng và ghi video.";
  const blocked = noVoice || exported;
  const start = (replace: boolean) => {
    onOpenChange(false);
    onRemake(replace);
  };
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent title="Tạo lại video">
        <DialogDescription className="sr-only">Chọn giữ hay ghi đè video đã lưu</DialogDescription>
        <p className="bg-accent/50 rounded-lg px-3 py-2.5 text-sm" role="status">
          {work}
        </p>
        <div className="mt-5 grid gap-4">
          <div>
            <Button size="lg" className="w-full" disabled={blocked} onClick={() => start(false)}>
              <FilePlusIcon weight="fill" /> Lưu thành tệp mới
            </Button>
            <p className="text-muted-foreground mt-1.5 text-sm">{lastVideo ? "Nằm cạnh bản cũ, dưới tên khác. Bản cũ giữ nguyên." : "Bản cũ không còn ở chỗ đã lưu. Video mới nằm ở thư mục đó, hoặc cạnh video gốc."}</p>
          </div>
          {lastVideo && (
            <div>
              <Button size="lg" variant="outline" className="w-full" aria-describedby="dub-remake-replaces" disabled={blocked || !lastVideoFits} onClick={() => start(true)}>
                <ArrowsClockwiseIcon /> Ghi đè bản cũ
              </Button>
              <p id="dub-remake-replaces" className="text-muted-foreground mt-1.5 text-sm [overflow-wrap:anywhere]">
                {lastVideoFits
                  ? `Thay ${fileName(lastVideo)} và tệp phụ đề đi kèm nếu có. Không lấy lại được bản trước.`
                  : `${fileName(lastVideo)} là loại video khác, nên chỉ lưu được thành tệp mới.`}
              </p>
            </div>
          )}
        </div>
      </DialogContent>
    </Dialog>
  );
}
