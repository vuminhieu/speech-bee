import { ArrowCounterClockwiseIcon, SpeakerHighIcon, SpinnerIcon, StopIcon, UserSoundIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { memo, useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { isShortened, lineProblem, readText, timeOf } from "@/lib/dub-lines";
import type { DubLine, LineChange } from "@/lib/dubbing-api";
import { clock } from "@/lib/format";

interface Props {
  index: number;
  line: DubLine;
  current: boolean;
  preview: "loading" | "playing" | null;
  onSeek: (seconds: number) => void;
  /** Resolves to false when it could not be saved. */
  onChange: (change: LineChange) => Promise<boolean>;
  onPreview: (index: number, text: string) => void;
}

/** One sentence. Only visible rows are drawn, because a film has more than a thousand. */
export const DubLineRow = memo(function DubLineRow({ index, line, current, preview, onSeek, onChange, onPreview }: Props) {
  const saved = readText(line);
  const [text, setText] = useState(saved);
  /** What the project has or is about to have. */
  const sent = useRef(saved);
  useEffect(() => {
    const before = sent.current;
    sent.current = saved;
    // Words typed since then are newer than this answer.
    setText((text) => (text === before ? saved : text));
  }, [saved]);
  const problem = lineProblem(line);
  const number = index + 1;

  const save = async () => {
    const vi = text.trim();
    setText(vi);
    if (vi === sent.current) return;
    sent.current = vi;
    if (!(await onChange({ index, vi })) && sent.current === vi) sent.current = saved;
  };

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
        <p className="selectable text-muted-foreground text-[0.8125rem]">{line.en}</p>
        <textarea
          aria-label={`Lời Việt câu ${number}`}
          rows={1}
          value={text}
          onChange={(e) => setText(e.target.value)}
          onBlur={() => void save()}
          className={cn(
            "focus-visible:border-ring focus-visible:ring-ring/50 hover:border-border -ml-2 block field-sizing-content w-full resize-none rounded-md border border-transparent bg-transparent px-2 py-0.5 text-base outline-none focus-visible:ring-3",
            line.skip && "line-through opacity-50",
          )}
        />
        {problem && <p className="text-destructive text-[0.8125rem]">{problem}</p>}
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
          title={line.skip ? "Đang giữ tiếng gốc. Bấm để đọc tiếng Việt" : "Giữ tiếng gốc ở câu này"}
          aria-label={`Giữ tiếng gốc câu ${number}`}
          aria-pressed={line.skip}
          disabled={!line.vi}
          onClick={() => void onChange({ index, skip: !line.skip })}
          className={cn(line.skip && "bg-accent text-accent-foreground")}
        >
          <UserSoundIcon weight={line.skip ? "fill" : "regular"} />
        </Button>
      </div>
    </li>
  );
});
