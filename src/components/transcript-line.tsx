import { PencilSimpleIcon } from "@phosphor-icons/react";
import { memo, useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import type { Segment } from "@/lib/api";
import { clock } from "@/lib/format";

/** Typed words are saved after this pause too, in case the app is closed before the line is left. */
const SAVE_DELAY_MS = 800;

interface Props {
  index: number;
  segment: Segment;
  onChange: (index: number, text: string) => void;
}

/** What was heard at one time. A click corrects it; dragging still selects text across lines. */
export const TranscriptLine = memo(function TranscriptLine({ index, segment, onChange }: Props) {
  const [text, setText] = useState<string | null>(null);
  /** For Escape. */
  const before = useRef("");
  /** The field also loses the focus when it goes away, and must not save then. */
  const cancelled = useRef(false);
  const editing = text !== null;

  const edit = () => {
    before.current = segment.text;
    cancelled.current = false;
    setText(segment.text);
  };
  const save = (value: string) => {
    if (value.trim() !== segment.text) onChange(index, value.trim());
  };

  useEffect(() => {
    if (text === null) return;
    const timer = setTimeout(() => save(text), SAVE_DELAY_MS);
    return () => clearTimeout(timer);
  }, [text]);

  return (
    <li className="group hover:bg-muted/50 flex gap-5 rounded-lg py-2 [contain-intrinsic-size:auto_3rem] [content-visibility:auto]">
      <time className="text-muted-foreground w-12 shrink-0 pt-0.5 text-right text-sm tabular-nums">{clock(segment.start)}</time>
      {editing ? (
        <textarea
          autoFocus
          aria-label={`Sửa câu lúc ${clock(segment.start)}`}
          value={text}
          onChange={(e) => setText(e.target.value)}
          onBlur={() => {
            if (!cancelled.current) save(text);
            setText(null);
          }}
          onKeyDown={(e) => {
            if (e.key === "Escape") {
              cancelled.current = true;
              if (before.current !== segment.text) onChange(index, before.current);
              setText(null);
            } else if (e.key === "Enter" && !e.nativeEvent.isComposing) {
              e.preventDefault();
              e.currentTarget.blur();
            }
          }}
          className="border-ring ring-ring/50 -my-1 -ml-2 field-sizing-content w-full max-w-[calc(76ch+1rem)] resize-none rounded-md border bg-transparent px-2 py-0.5 text-base leading-relaxed ring-3 outline-none"
        />
      ) : (
        <>
          <p
            className="max-w-[76ch] cursor-text text-base leading-relaxed"
            title="Bấm để sửa"
            onClick={() => {
              if (window.getSelection()?.isCollapsed !== false) edit();
            }}
          >
            {segment.text || <span className="text-muted-foreground italic">Đã để trống</span>}
          </p>
          <Button
            variant="ghost"
            size="icon-sm"
            className="opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
            aria-label={`Sửa câu lúc ${clock(segment.start)}`}
            onClick={edit}
          >
            <PencilSimpleIcon />
          </Button>
        </>
      )}
    </li>
  );
});
