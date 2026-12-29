import { ArrowCounterClockwiseIcon, PlayIcon } from "@phosphor-icons/react";
import { Button } from "@/components/ui/button";
import { readText } from "@/lib/dub-lines";
import { type DubbingLanguage, type DubLine, LANGUAGE_CODES } from "@/lib/dubbing-api";
import { clock } from "@/lib/format";

interface Props {
  lines: DubLine[];
  /** What the original words are written in. */
  language: DubbingLanguage;
  onSeek: (seconds: number) => void;
  /** Numbers in `lines`. */
  onRestore: (indices: number[]) => void;
}

/** The lines the user deleted, in place of those the video has. */
export function DubRemovedLines({ lines, language, onSeek, onRestore }: Props) {
  return (
    <>
      <div className="flex items-center gap-2 pb-2 text-sm">
        <p className="text-muted-foreground mr-auto">Các câu này không được đọc và không có phụ đề.</p>
        {lines.length > 1 && (
          <Button variant="outline" size="sm" onClick={() => onRestore([...lines.keys()])}>
            <ArrowCounterClockwiseIcon /> Lấy lại tất cả
          </Button>
        )}
      </div>
      <ol className="min-h-0 flex-1 overflow-y-auto pb-4">
        {lines.map((line, index) => (
          <li key={index} className="hover:bg-muted/50 focus-within:bg-muted/50 flex items-start gap-2.5 rounded-xl px-2 py-2.5">
            <button
              type="button"
              aria-label={`Xem video từ ${clock(line.start)}`}
              title="Xem đoạn này"
              onClick={() => onSeek(line.start)}
              className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 flex h-5 w-16 shrink-0 items-center gap-1 rounded-md pl-1.5 text-[0.8125rem] tabular-nums outline-none focus-visible:ring-3"
            >
              <PlayIcon weight="fill" className="size-2.5 shrink-0" /> {clock(line.start)}
            </button>
            <div className="selectable min-w-0 flex-1 [overflow-wrap:anywhere]">
              {line.en && (
                <p lang={LANGUAGE_CODES[language]} className="text-muted-foreground text-[0.8125rem]">
                  {line.en}
                </p>
              )}
              <p>{readText(line)}</p>
            </div>
            <Button variant="outline" size="sm" aria-label={`Lấy lại câu ở ${clock(line.start)}`} onClick={() => onRestore([index])}>
              <ArrowCounterClockwiseIcon /> Lấy lại
            </Button>
          </li>
        ))}
      </ol>
    </>
  );
}
