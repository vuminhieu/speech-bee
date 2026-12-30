import { ArrowCounterClockwiseIcon, DotsThreeIcon, PlayIcon, SpeakerHighIcon, SpinnerIcon, StopIcon, SubtitlesSlashIcon, TrashIcon, UserSoundIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { memo, useCallback, useRef } from "react";
import { DubLineField } from "@/components/dub-line-field";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { useSavedText } from "@/hooks/use-saved-text";
import { describeReading } from "@/lib/dub-emotions";
import { isShortened, lineProblem, readText, timeOf } from "@/lib/dub-lines";
import { type DubbingLanguage, type DubLine, LANGUAGE_CODES, type LineChange } from "@/lib/dubbing-api";
import { clock } from "@/lib/format";

interface Props {
  index: number;
  line: DubLine;
  current: boolean;
  /** What `line.en` is written in. */
  language: DubbingLanguage;
  /** The translation is not approved yet, so the original can be corrected too. */
  reviewing: boolean;
  /** False when the video only gets subtitles. */
  readAloud: boolean;
  /** Only a guess, before it is read. */
  tooLong: boolean;
  preview: "loading" | "playing" | null;
  /** Of its own voice, or null when it has that of the video. */
  voiceName: string | null;
  /** Whether it is among the chosen ones. Null while lines are not being chosen. */
  picked: boolean | null;
  /** `range`: all lines since the last one too. */
  onPick: (index: number, range: boolean) => void;
  onTools: (index: number) => void;
  /** Missing for the only line. */
  onRemove?: (index: number) => void;
  onSeek: (seconds: number) => void;
  /** Resolves to false when it could not be saved. */
  onChange: (change: LineChange) => Promise<boolean>;
  onPreview: (index: number, text: string, line: DubLine) => void;
}

/** One sentence. Only visible rows are drawn, because a film has more than a thousand. */
export const DubLineRow = memo(function DubLineRow({ index, line, language, current, reviewing, readAloud, tooLong, preview, voiceName, picked, onPick, onTools, onRemove, onSeek, onChange, onPreview }: Props) {
  const number = index + 1;
  const rowRef = useRef<HTMLLIElement>(null);
  const viLabel = `Lời Việt câu ${number}`;
  const enLabel = `Lời gốc câu ${number}`;
  const isVietnameseFocused = useCallback(() => {
    const box = rowRef.current?.querySelector(`textarea[aria-label="${viLabel}"]`);
    return box !== null && document.activeElement === box;
  }, [viLabel]);
  const isOriginalFocused = useCallback(() => {
    const box = rowRef.current?.querySelector(`textarea[aria-label="${enLabel}"]`);
    return box !== null && document.activeElement === box;
  }, [enLabel]);
  const vietnamese = useSavedText(readText(line), (vi) => onChange({ index, vi }), false, number, isVietnameseFocused, "vi");
  const lang = LANGUAGE_CODES[language];
  const original = useSavedText(line.en, (en) => onChange({ index, en }), true, number, isOriginalFocused, "en");
  const { text } = vietnamese;
  const problem = lineProblem(line, readAloud);
  const SkipIcon = readAloud ? UserSoundIcon : SubtitlesSlashIcon;
  const own = describeReading(voiceName, line.emotion);

  const preserved = readAloud ? "giữ tiếng gốc" : "không có phụ đề";

  return (
    <li
      ref={rowRef}
      id={`dub-line-${index}`}
      className={cn(
        "flex gap-2.5 rounded-xl px-2 py-2.5 [contain-intrinsic-size:auto_6rem] [content-visibility:auto]",
        current ? "bg-accent/50" : "hover:bg-muted/50 focus-within:bg-muted/50",
      )}
    >
      {picked !== null && (
        <Checkbox
          className="mt-1"
          checked={picked}
          aria-label={`Chọn câu ${number}`}
          // The change itself does not tell about Shift.
          onClick={(event) => {
            event.preventDefault();
            onPick(index, event.shiftKey);
          }}
        />
      )}
      <div className={cn("shrink-0", readAloud ? "w-28" : "w-22")}>
        <button
          type="button"
          data-player-plays=""
          aria-label={`Xem video từ câu ${number}, ${clock(line.start)}`}
          title="Xem đoạn này"
          onClick={() => onSeek(Math.min(line.start, timeOf(line).from))}
          className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 flex h-5 w-full items-center gap-1 rounded-md pl-1.5 text-[0.8125rem] tabular-nums outline-none focus-visible:ring-3"
        >
          <PlayIcon weight="fill" className="size-2.5 shrink-0" /> {clock(line.start)}
        </button>
        {/* Always there: nobody looks for buttons that only appear under the mouse. */}
        <div className="text-muted-foreground mt-1 flex">
          <Button
            hidden={!readAloud}
            variant="ghost"
            size="icon-sm"
            title="Nghe câu này"
            aria-label={preview === "playing" ? `Dừng câu ${number}` : `Nghe câu ${number}`}
            disabled={preview === "loading" || !text.trim()}
            onClick={() => onPreview(index, text, line)}
          >
            {preview === "loading" ? <SpinnerIcon className="animate-spin" /> : preview === "playing" ? <StopIcon weight="fill" /> : <SpeakerHighIcon />}
          </Button>
          <Button
            variant="ghost"
            size="icon-sm"
            title={
              readAloud
                ? line.skip ? "Đang giữ tiếng gốc. Bấm để đọc tiếng Việt" : "Giữ tiếng gốc ở câu này"
                : line.skip ? "Đang không có phụ đề. Bấm để hiện lại" : "Bỏ phụ đề ở câu này"
            }
            aria-label={`${readAloud ? "Giữ tiếng gốc" : "Bỏ phụ đề"} câu ${number}`}
            aria-pressed={line.skip}
            // Before the approval, a line without a translation can still get one.
            disabled={!line.vi && (!reviewing || line.edited)}
            onClick={() => void onChange({ index, skip: !line.skip })}
            className={cn(line.skip && "bg-accent text-accent-foreground")}
          >
            <SkipIcon weight={line.skip ? "fill" : "regular"} />
          </Button>
          <Button variant="ghost" size="icon-sm" title="Mốc giờ, tách, gộp, đổi giọng, cảm xúc" aria-label={`Chỉnh câu ${number}`} onClick={() => onTools(index)}>
            <DotsThreeIcon weight="bold" />
          </Button>
          <Button variant="ghost" size="icon-sm" data-remove title="Xóa câu này" aria-label={`Xóa câu ${number}`} disabled={!onRemove} onClick={() => onRemove?.(index)}>
            <TrashIcon />
          </Button>
        </div>
      </div>
      <div className="min-w-0 flex-1">
        {/* There are none when the user brought Vietnamese subtitles. */}
        {!line.en ? null : reviewing ? (
          <>
            <DubLineField label={`Lời gốc câu ${number}`} field={original} fieldKind="en" lang={lang} quiet className="mb-1.5" />
            {line.heard && (
              <p title="Lời gốc đã được sửa theo phụ đề trong hình" className="text-muted-foreground mb-1.5 flex items-start gap-2 px-2.5 text-[0.8125rem]">
                <span className="selectable min-w-0 [overflow-wrap:anywhere]">
                  Máy nghe: <span lang={lang}>{line.heard}</span>
                </span>
                <Button variant="outline" size="xs" aria-label={`Dùng lời nghe ở câu ${number}`} onClick={() => void onChange({ index, en: line.heard ?? undefined })}>
                  <ArrowCounterClockwiseIcon /> Dùng lời nghe
                </Button>
              </p>
            )}
          </>
        ) : (
          <p lang={lang} className="selectable text-muted-foreground mb-1 px-2.5 text-[0.8125rem] [overflow-wrap:anywhere]">
            {line.en}
          </p>
        )}
        <DubLineField
          label={`Lời Việt câu ${number}`}
          field={vietnamese}
          fieldKind="vi"
          edited={line.edited}
          placeholder={line.edited || !reviewing ? `Để trống: ${preserved}` : "Tự viết câu tiếng Việt ở đây"}
          className={cn(line.skip && "line-through opacity-60")}
        />
        {own !== null && readAloud && <p className="text-muted-foreground mt-1 px-2.5 text-[0.8125rem]">{own}</p>}
        {problem && <p className="text-destructive mt-1 px-2.5 text-[0.8125rem]">{problem}</p>}
        {tooLong && (
          <p className="text-shortened mt-1 px-2.5 text-[0.8125rem]">{line.edited || !line.en ? "Có thể quá dài, sẽ phải đọc nhanh" : "Có thể quá dài, ứng dụng có thể rút gọn khi đọc"}</p>
        )}
        {isShortened(line) && (
          <details className="mt-1 px-2.5 text-[0.8125rem]">
            <summary className="text-shortened focus-visible:ring-ring/50 w-fit cursor-pointer rounded-sm outline-none focus-visible:ring-3">Đã rút gọn cho kịp hình</summary>
            <p className="text-muted-foreground flex items-start gap-2 pt-1">
              <span className="selectable min-w-0">{line.vi}</span>
              <Button variant="outline" size="xs" onClick={() => void onChange({ index, vi: line.vi })}>
                <ArrowCounterClockwiseIcon /> Dùng bản đầy đủ
              </Button>
            </p>
          </details>
        )}
      </div>
    </li>
  );
});
