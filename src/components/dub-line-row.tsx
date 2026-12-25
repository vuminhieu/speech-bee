import { ArrowCounterClockwiseIcon, SpeakerHighIcon, SpinnerIcon, StopIcon, SubtitlesSlashIcon, UserSoundIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { memo } from "react";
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

const BOX =
  "focus-visible:border-ring focus-visible:ring-ring/50 hover:border-border -ml-2 block field-sizing-content w-full resize-none rounded-md border border-transparent bg-transparent px-2 py-0.5 outline-none focus-visible:ring-3";

/** One sentence. Only visible rows are drawn, because a film has more than a thousand. */
export const DubLineRow = memo(function DubLineRow({ index, line, language, current, reviewing, readAloud, tooLong, preview, onSeek, onChange, onPreview }: Props) {
  const vietnamese = useSavedText(readText(line), (vi) => onChange({ index, vi }));
  const lang = language === "chinese" ? "zh" : "en";
  const original = useSavedText(line.en, (en) => onChange({ index, en }), true);
  const { text } = vietnamese;
  const problem = lineProblem(line, readAloud);
  const SkipIcon = readAloud ? UserSoundIcon : SubtitlesSlashIcon;
  const number = index + 1;

  return (
    <li
      id={`dub-line-${index}`}
      className={cn("group flex gap-3 rounded-lg px-2 py-2 [contain-intrinsic-size:auto_5rem] [content-visibility:auto]", current ? "bg-accent/50" : "hover:bg-muted/50")}
    >
      <button
        type="button"
        aria-label={`Xem video từ câu ${number}, ${clock(line.start)}`}
        title="Xem đoạn này"
        onClick={() => onSeek(Math.min(line.start, timeOf(line).from))}
        className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 h-5 w-12 shrink-0 rounded-md text-right text-[0.8125rem] tabular-nums outline-none focus-visible:ring-3"
      >
        {clock(line.start)}
      </button>
      <div className="min-w-0 flex-1">
        {reviewing ? (
          <textarea
            aria-label={`Lời gốc câu ${number}`}
            lang={lang}
            rows={1}
            value={original.text}
            onChange={(e) => original.setText(e.target.value)}
            onBlur={() => void original.save()}
            className={cn(BOX, "text-muted-foreground text-[0.8125rem]")}
          />
        ) : (
          <p lang={lang} className="selectable text-muted-foreground text-[0.8125rem] [overflow-wrap:anywhere]">{line.en}</p>
        )}
        <textarea
          aria-label={`Lời Việt câu ${number}`}
          rows={1}
          value={text}
          onChange={(e) => vietnamese.setText(e.target.value)}
          onBlur={() => void vietnamese.save()}
          className={cn(BOX, "text-base", line.skip && "line-through opacity-50")}
        />
        {problem && <p className="text-destructive text-[0.8125rem]">{problem}</p>}
        {tooLong && (
          <p className="text-shortened text-[0.8125rem]">{line.edited ? "Có thể quá dài, sẽ phải đọc nhanh" : "Có thể quá dài, ứng dụng có thể rút gọn khi đọc"}</p>
        )}
        {isShortened(line) && (
          <details className="text-[0.8125rem]">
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
      <div
        className={cn(
          "flex shrink-0 gap-0.5 group-focus-within:opacity-100 group-hover:opacity-100",
          !current && !line.skip && preview === null && "opacity-0",
        )}
      >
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
    </li>
  );
});
