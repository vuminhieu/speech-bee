import { ArrowCounterClockwiseIcon, PlayIcon, SpeakerHighIcon, SpinnerIcon, StopIcon, SubtitlesSlashIcon, UserSoundIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { memo } from "react";
import { DubLineField } from "@/components/dub-line-field";
import { Button } from "@/components/ui/button";
import { useSavedText } from "@/hooks/use-saved-text";
import { isShortened, lineProblem, readText, timeOf } from "@/lib/dub-lines";
import type { DubbingLanguage, DubLine, LineChange } from "@/lib/dubbing-api";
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
  onSeek: (seconds: number) => void;
  /** Resolves to false when it could not be saved. */
  onChange: (change: LineChange) => Promise<boolean>;
  onPreview: (index: number, text: string) => void;
}

/** One sentence. Only visible rows are drawn, because a film has more than a thousand. */
export const DubLineRow = memo(function DubLineRow({ index, line, language, current, reviewing, readAloud, tooLong, preview, onSeek, onChange, onPreview }: Props) {
  const vietnamese = useSavedText(readText(line), (vi) => onChange({ index, vi }));
  const lang = language === "chinese" ? "zh" : "en";
  const original = useSavedText(line.en, (en) => onChange({ index, en }), true);
  const { text } = vietnamese;
  const problem = lineProblem(line, readAloud);
  const SkipIcon = readAloud ? UserSoundIcon : SubtitlesSlashIcon;
  const number = index + 1;

  const preserved = readAloud ? "giữ tiếng gốc" : "không có phụ đề";

  return (
    <li
      id={`dub-line-${index}`}
      className={cn(
        "flex gap-2.5 rounded-xl px-2 py-2.5 [contain-intrinsic-size:auto_6rem] [content-visibility:auto]",
        current ? "bg-accent/50" : "hover:bg-muted/50 focus-within:bg-muted/50",
      )}
    >
      <div className="w-15 shrink-0">
        <button
          type="button"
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
            onClick={() => onPreview(index, text)}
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
        </div>
      </div>
      <div className="min-w-0 flex-1">
        {/* There are none when the user brought Vietnamese subtitles. */}
        {!line.en ? null : reviewing ? (
          <DubLineField label={`Lời gốc câu ${number}`} field={original} lang={lang} quiet className="mb-1.5" />
        ) : (
          <p lang={lang} className="selectable text-muted-foreground mb-1 px-2.5 text-[0.8125rem] [overflow-wrap:anywhere]">
            {line.en}
          </p>
        )}
        <DubLineField
          label={`Lời Việt câu ${number}`}
          field={vietnamese}
          edited={line.edited}
          placeholder={line.edited || !reviewing ? `Để trống: ${preserved}` : "Tự viết câu tiếng Việt ở đây"}
          className={cn(line.skip && "line-through opacity-60")}
        />
        {problem && <p className="text-destructive mt-1 px-2.5 text-[0.8125rem]">{problem}</p>}
        {tooLong && (
          <p className="text-shortened mt-1 px-2.5 text-[0.8125rem]">{line.edited ? "Có thể quá dài, sẽ phải đọc nhanh" : "Có thể quá dài, ứng dụng có thể rút gọn khi đọc"}</p>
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
