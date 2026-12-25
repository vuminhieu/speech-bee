import { SpeakerHighIcon, SpinnerIcon, TextAlignLeftIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useEffect, useRef } from "react";
import { HoneycombProgress } from "@/components/honeycomb-progress";
import { Kbd } from "@/components/motion-primitives";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Slider } from "@/components/ui/slider";
import type { RunningSpeech } from "@/hooks/use-speech";
import { MAX_SPEECH_CHARS, roughDuration, speechSeconds } from "@/lib/speech-estimate";

export const MIN_SPEED = 0.5;
export const MAX_SPEED = 2;

const SPEED_PRESETS = [0.75, 1, 1.25, 1.5];

/** Shorter texts are heard so soon that an estimate only distracts. */
const ESTIMATE_FROM_CHARS = 200;

// The same rows while reading, so nothing jumps when it starts or ends.
const FRAME = "bg-background/45 border-t px-4 py-2.5 short:py-1.5";
const INFO_ROW = "mb-1.5 flex h-7 items-center gap-3 text-sm tabular-nums short:mb-0.5";
const MAIN_BUTTON = "h-11 px-5 text-base";

interface Props {
  /** Length of what the main button reads. */
  chars: number;
  isSelection: boolean;
  /** Why nothing can be read now. */
  blocked: string | null;
  running: RunningSpeech | null;
  speed: number;
  onSpeedChange: (speed: number) => void;
  onSpeak: () => void;
  /** Missing when the cursor is at the start or the end. */
  onSpeakFromCursor?: () => void;
  onCancel: () => void;
}

/** Bottom of the sheet: how much will be read, how fast, and the button to start or cancel. */
export function SpeechControls({ chars, isSelection, blocked, running, speed, onSpeedChange, onSpeak, onSpeakFromCursor, onCancel }: Props) {
  const tooLong = chars > MAX_SPEECH_CHARS;
  const count = `${isSelection ? "Đã chọn " : ""}${chars.toLocaleString("vi-VN")} ký tự`;
  const estimate = chars >= ESTIMATE_FROM_CHARS ? ` · nghe ${roughDuration(speechSeconds(chars, speed))}` : "";
  const limit = `Quá ${MAX_SPEECH_CHARS.toLocaleString("vi-VN")} ký tự mỗi lần đọc. Hãy bôi đen phần cần đọc.`;

  const mainButton = useRef<HTMLButtonElement>(null);
  const inParts = (running?.progress?.total ?? 0) > 1;
  const wasInParts = useRef(inParts);
  // The button that had the focus is replaced by another one, which should have it then.
  useEffect(() => {
    if (wasInParts.current !== inParts && document.activeElement === document.body) mainButton.current?.focus();
    wasInParts.current = inParts;
  }, [inParts]);

  if (running?.progress && running.progress.total > 1) {
    const { progress, cancelling } = running;
    return (
      <div className={FRAME}>
        <div className={INFO_ROW}>
          <span className="truncate font-medium">{partLabel(running)}</span>
          <span className="sr-only" aria-live="polite">
            {`Đã đọc ${Math.floor(progress.share * 4) * 25}%`}
          </span>
        </div>
        <div className="flex items-center gap-5">
          <HoneycombProgress progress={progress} />
          <Button ref={mainButton} variant="outline" className={cn(MAIN_BUTTON, "ml-auto")} disabled={cancelling} onClick={onCancel}>
            {cancelling ? <SpinnerIcon className="size-5 animate-spin" /> : <XIcon className="size-5" />}
            {cancelling ? "Đang hủy" : "Hủy"}
          </Button>
        </div>
      </div>
    );
  }

  return (
    <div className={FRAME}>
      <div className={INFO_ROW}>
        <span id="speak-hint" className={cn("truncate", tooLong ? "text-destructive font-medium" : "text-muted-foreground")}>
          {tooLong ? limit : (blocked ?? count + estimate)}
        </span>
        {onSpeakFromCursor && !running && (
          <Button variant="ghost" size="sm" className="ml-auto" onClick={onSpeakFromCursor}>
            <TextAlignLeftIcon /> Đọc từ con trỏ
          </Button>
        )}
      </div>
      <div className="flex flex-wrap items-center gap-3">
        <Label htmlFor="speed" className="text-muted-foreground shrink-0 font-normal">
          Tốc độ
        </Label>
        <Slider
          id="speed"
          aria-label="Tốc độ đọc"
          className="max-w-32 min-w-12 flex-1"
          min={MIN_SPEED}
          max={MAX_SPEED}
          step={0.05}
          value={[speed]}
          onValueChange={([value]) => onSpeedChange(value)}
        />
        <span className="w-10 shrink-0 text-sm font-medium tabular-nums">{speed.toLocaleString("vi-VN")}×</span>
        <div className="hidden items-center gap-1 @min-[38rem]/sheet:flex" role="group" aria-label="Mốc tốc độ nhanh">
          {SPEED_PRESETS.map((preset) => (
            <button
              key={preset}
              type="button"
              onClick={() => onSpeedChange(preset)}
              className={cn(
                "focus-visible:ring-ring/50 cursor-pointer rounded-md px-1.5 py-0.5 text-xs tabular-nums transition-colors duration-150 outline-none focus-visible:ring-3",
                Math.abs(speed - preset) < 0.01 ? "bg-accent text-accent-foreground font-medium" : "text-muted-foreground hover:bg-muted hover:text-foreground",
              )}
            >
              {preset.toLocaleString("vi-VN")}×
            </button>
          ))}
        </div>
        <Button
          ref={mainButton}
          className={cn(MAIN_BUTTON, "ml-auto gap-2")}
          title="Ctrl + Enter"
          disabled={running !== null || blocked !== null || tooLong}
          onClick={onSpeak}
          aria-describedby="speak-hint"
        >
          {running ? <SpinnerIcon className="size-5 animate-spin" /> : <SpeakerHighIcon weight="fill" className="size-5" />}
          <span>{running ? "Đang tạo giọng" : isSelection ? "Đọc phần chọn" : "Đọc"}</span>
          {!running && (
            <Kbd className="border-primary-foreground/20 bg-primary-foreground/10 text-primary-foreground/85 hidden shadow-none @min-[23rem]/sheet:inline-flex">
              Ctrl+↵
            </Kbd>
          )}
        </Button>
      </div>
    </div>
  );
}

function partLabel({ progress, secondsLeft, cancelling }: RunningSpeech): string {
  if (!progress) return "";
  if (cancelling) return "Đang đọc nốt phần này rồi dừng…";
  const left = secondsLeft === null ? "" : `, còn ${roughDuration(secondsLeft)}`;
  return `Phần ${progress.done + 1}/${progress.total}${left}`;
}
