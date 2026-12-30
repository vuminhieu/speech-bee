import { DotsThreeIcon, PlayIcon, SpeakerHighIcon, SpinnerIcon, StopIcon } from "@phosphor-icons/react";
import { useCallback, useEffect, useRef } from "react";
import { DubEmotionSelect } from "@/components/dub-emotion-select";
import { DubLineField } from "@/components/dub-line-field";
import { DubVoiceSelect } from "@/components/dub-voice-select";
import { Button } from "@/components/ui/button";
import { useSavedText } from "@/hooks/use-saved-text";
import type { Voice } from "@/lib/api";
import { lineProblem, readText, timeOf } from "@/lib/dub-lines";
import { type DubbingLanguage, type DubLine, LANGUAGE_CODES, type LineChange } from "@/lib/dubbing-api";
import { clock } from "@/lib/format";

interface Props {
  index: number;
  line: DubLine;
  language: DubbingLanguage;
  readAloud: boolean;
  voices: Voice[];
  /** Id of the voice of the video. */
  usualVoice: string;
  preview: "loading" | "playing" | null;
  /** The user came here with Enter from the line before, and goes on typing. */
  takesFocus: boolean;
  onChange: (change: LineChange) => Promise<boolean>;
  onPreview: (index: number, text: string, line: DubLine) => void;
  onSeek: (seconds: number) => void;
  onTools: (index: number) => void;
  /** Leads to the next line. Missing at the last one. */
  onNext?: () => void;
}

/** The line that is worked on, large and right below the picture. Mount it anew for every line. */
export function DubLineFocus({ index, line, language, readAloud, voices, usualVoice, preview, takesFocus, onChange, onPreview, onSeek, onTools, onNext }: Props) {
  const number = index + 1;
  const root = useRef<HTMLElement>(null);
  const isFocused = useCallback(() => {
    const box = root.current?.querySelector("textarea");
    return box !== null && document.activeElement === box;
  }, []);
  const field = useSavedText(readText(line), (vi) => onChange({ index, vi }), false, number, isFocused, "vi");
  useEffect(() => {
    if (!takesFocus) return;
    const box = root.current?.querySelector("textarea");
    box?.focus({ preventScroll: true });
    box?.setSelectionRange(box.value.length, box.value.length);
  }, [takesFocus]);
  const problem = lineProblem(line, readAloud);
  const more = (
    <Button variant="ghost" className="ml-auto shrink-0" size="icon-sm" title="Mốc giờ, tách, gộp" aria-label={`Mốc giờ, tách, gộp câu ${number}`} onClick={() => onTools(index)}>
      <DotsThreeIcon weight="bold" />
    </Button>
  );
  return (
    <section ref={root} aria-label="Câu đang chọn" className="bg-background/50 mt-4 rounded-2xl border p-3.5">
      <div className="mb-2.5 flex flex-wrap items-center gap-1.5">
        <h2 className="bg-accent text-accent-foreground mr-auto rounded-full px-2.5 py-0.5 font-sans text-[0.8125rem] font-medium tracking-normal tabular-nums">
          Câu {number}, {clock(line.start)}
        </h2>
        <Button variant="outline" size="sm" data-player-plays="" onClick={() => onSeek(Math.min(line.start, timeOf(line).from))}>
          <PlayIcon /> Xem đoạn này
        </Button>
        {readAloud && (
          <Button variant="outline" size="sm" aria-disabled={preview === "loading"} disabled={!field.text.trim()} onClick={() => preview !== "loading" && onPreview(index, field.text, line)}>
            {preview === "loading" ? <SpinnerIcon className="animate-spin" /> : preview === "playing" ? <StopIcon weight="fill" /> : <SpeakerHighIcon />}
            {preview === "playing" ? "Dừng" : "Nghe câu này"}
          </Button>
        )}
        {!readAloud && more}
      </div>
      {line.en && (
        <p lang={LANGUAGE_CODES[language]} className="selectable text-muted-foreground mb-1.5 px-2.5 text-sm [overflow-wrap:anywhere]">
          {line.en}
        </p>
      )}
      <DubLineField label={`Lời Việt câu ${number}, ô lớn`} field={field} fieldKind="vi" edited={line.edited} large placeholder="Tự viết câu tiếng Việt ở đây" onNext={onNext} />
      {problem && <p className="text-destructive mt-1.5 px-2.5 text-[0.8125rem]">{problem}</p>}
      {readAloud && (
        <div className="mt-2.5 flex flex-wrap items-center gap-2 text-sm">
          <span className="text-muted-foreground shrink-0 pl-2.5">Giọng</span>
          <DubVoiceSelect label={`Giọng đọc câu ${number}`} className="h-8 w-64 shrink" voices={voices} usual={usualVoice} value={line.voice} onChange={(voice) => void onChange({ index, voice: voice ?? "" })} />
          <span className="text-muted-foreground shrink-0 pl-2.5">Cảm xúc</span>
          <DubEmotionSelect label={`Cảm xúc câu ${number}`} className="h-8 shrink-0" value={line.emotion} onChange={(emotion) => void onChange({ index, emotion })} />
          {more}
        </div>
      )}
    </section>
  );
}
