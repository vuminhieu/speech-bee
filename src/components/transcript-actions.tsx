import { ArrowsClockwiseIcon, CopyIcon, DownloadSimpleIcon } from "@phosphor-icons/react";
import { MODELS } from "@/components/transcribe-panel";
import { Button } from "@/components/ui/button";
import type { SttModel } from "@/lib/api";
import { clock, duration } from "@/lib/format";
import type { SavedTranscript } from "@/lib/saved-api";

interface Props {
  transcript: SavedTranscript;
  /** Chosen for the next transcript. */
  model: SttModel;
  busy: boolean;
  /** Nothing was heard, or all of it was deleted. */
  empty: boolean;
  onCopy: () => void;
  onSave: () => void;
  onAgain: () => void;
}

const modelName = (id: SttModel) => MODELS.find((model) => model.id === id)?.name;

/** What can be done with the open transcript: on top of the pane, or a row above the text when the screen is narrow. */
export function TranscriptActions({ transcript, model, busy, empty, onCopy, onSave, onAgain }: Props) {
  const { audioSeconds, elapsedSeconds, sourceExists } = transcript;
  return (
    <section
      aria-label="Bản đang mở"
      className="-order-1 flex flex-wrap items-center gap-2 border-t px-7 pt-4 pb-3 @min-[62rem]/screen:order-first @min-[62rem]/screen:grid @min-[62rem]/screen:border-t-0 @min-[62rem]/screen:border-b @min-[62rem]/screen:px-0 @min-[62rem]/screen:pt-0 @min-[62rem]/screen:pb-5"
    >
      <h2 className="sr-only text-lg @min-[62rem]/screen:not-sr-only">Bản đang mở</h2>
      <div className="text-muted-foreground mr-auto min-w-0 text-sm @min-[62rem]/screen:mb-2">
        <p>
          Dài {clock(audioSeconds)}, {modelName(transcript.model)} chép trong {duration(elapsedSeconds)}
        </p>
        {!sourceExists && <p>Tệp gốc không còn ở chỗ cũ, nên không chép lại được.</p>}
      </div>
      <Button className="@min-[62rem]/screen:h-10" disabled={empty} onClick={onCopy}>
        <CopyIcon /> Sao chép
      </Button>
      <Button variant="outline" className="@min-[62rem]/screen:h-10" disabled={empty} onClick={onSave}>
        <DownloadSimpleIcon /> Lưu tệp TXT
      </Button>
      {!busy && transcript.model !== model && (
        <Button variant="outline" className="@min-[62rem]/screen:h-10" disabled={!sourceExists} onClick={onAgain}>
          <ArrowsClockwiseIcon /> Chép lại bằng {modelName(model)}
        </Button>
      )}
    </section>
  );
}
