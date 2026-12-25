import { ExportIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { DubResult } from "@/components/dub-result";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import type { Voice } from "@/lib/api";
import { hasVoice, RESULTS, voiceLeft, voiceSeconds } from "@/lib/dub-result";
import type { Dubbing, VideoAdds } from "@/lib/dubbing-api";
import { roughDuration } from "@/lib/speech-estimate";

interface Props {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  project: Dubbing;
  voices: Voice[];
  onExport: (adds: VideoAdds, burnSubtitles: boolean) => void;
}

export function DubExport({ open, onOpenChange, project, voices, onExport }: Props) {
  const [result, setResult] = useState({ adds: project.adds, burnSubtitles: project.burnSubtitles });
  const left = voiceLeft(project, result.adds);
  const noVoice = left !== null && !voices.some((voice) => voice.id === project.voice);
  const time = roughDuration((left?.share ?? 0) * voiceSeconds(project.source?.seconds ?? 0));
  const notice = noVoice
    ? `Giọng đọc của video này không còn. Hãy mở “Tùy chọn”, chọn “${RESULTS.find(({ id }) => id === result.adds)?.name}” rồi chọn giọng khác.`
    : left
      ? `${left.share === 1 ? "Video này chưa có giọng Việt." : `${left.lines.toLocaleString("vi-VN")} câu chưa có giọng.`} Phải đọc trước, mất ${time}.`
      : hasVoice(result.adds) && project.outdatedWords
        ? "Cách đọc của vài từ đã đổi, giọng đã có vẫn đọc theo cách cũ. Muốn đọc lại, hãy bấm “Đọc lại câu bị đổi” dưới video sau khi xuất."
        : null;
  return (
    <Dialog
      open={open}
      onOpenChange={(isOpen) => {
        // What was chosen but not exported is forgotten.
        if (!isOpen) setResult({ adds: project.adds, burnSubtitles: project.burnSubtitles });
        onOpenChange(isOpen);
      }}
    >
      <DialogContent title="Xuất video">
        <DialogDescription className="sr-only">Chọn video có gì rồi chọn nơi lưu</DialogDescription>
        <div className="grid gap-5">
          <DubResult value={result} onChange={(part) => setResult((previous) => ({ ...previous, ...part }))} />
          {notice && (
            <p className="bg-accent/50 rounded-lg px-3 py-2.5 text-sm" role="status">
              {notice}
            </p>
          )}
        </div>
        <Button
          size="lg"
          className="mt-5 w-full"
          disabled={noVoice}
          onClick={() => {
            onOpenChange(false);
            onExport(result.adds, result.burnSubtitles);
          }}
        >
          <ExportIcon weight="fill" /> {left ? "Chọn nơi lưu, đọc và xuất" : "Chọn nơi lưu và xuất"}
        </Button>
      </DialogContent>
    </Dialog>
  );
}
