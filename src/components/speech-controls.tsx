import { SpeakerHighIcon, SpinnerIcon, TextAlignLeftIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useEffect, useRef } from "react";
import { Kbd, StudioProgress } from "@/components/motion-primitives";
import { SpeedChoice } from "@/components/speed-choice";
import { Button } from "@/components/ui/button";
import { VoiceAvatar } from "@/components/voice-avatar";
import type { RunningSpeech } from "@/hooks/use-speech";
import type { Voice } from "@/lib/api";
import { MAX_SPEECH_CHARS, roughDuration, speechSeconds } from "@/lib/speech-estimate";
import { describeBriefly } from "@/lib/voice-list";

/** Shorter texts are heard so soon that an estimate only distracts. */
const ESTIMATE_FROM_CHARS = 200;

const MAIN_BUTTON = "h-11 shrink-0 gap-2 rounded-full px-5 text-base";
/** What a narrow sheet has no room for. */
const ROOMY = "hidden @min-[26rem]/sheet:inline";

interface Props {
  voice: Voice | undefined;
  /** Leads to it in the list of voices. */
  onShowVoice: () => void;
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

/** Bottom of the sheet: how much will be read, and a bar with the voice, the speed, and the button to start or cancel. */
export function SpeechControls({ voice, onShowVoice, chars, isSelection, blocked, running, speed, onSpeedChange, onSpeak, onSpeakFromCursor, onCancel }: Props) {
  const tooLong = chars > MAX_SPEECH_CHARS;
  const count = `${isSelection ? "Đã chọn " : ""}${chars.toLocaleString("vi-VN")} ký tự`;
  const estimate = chars >= ESTIMATE_FROM_CHARS ? ` · nghe ${roughDuration(speechSeconds(chars, speed))}` : "";
  const limit = `Quá ${MAX_SPEECH_CHARS.toLocaleString("vi-VN")} ký tự mỗi lần đọc. Hãy bôi đen phần cần đọc.`;

  const mainButton = useRef<HTMLButtonElement>(null);
  /** Set while a text is read that is long enough to be read in parts. */
  const parts = running?.progress && running.progress.total > 1 ? running.progress : null;
  const inParts = parts !== null;
  const wasInParts = useRef(inParts);
  // The button that had the focus is replaced by another one, which should have it then.
  useEffect(() => {
    if (wasInParts.current !== inParts && document.activeElement === document.body) mainButton.current?.focus();
    wasInParts.current = inParts;
  }, [inParts]);

  return (
    <div className="border-border/60 border-t px-3 pb-3 short:pb-2">
      {/* The same rows while reading, so nothing jumps when it starts or ends. */}
      <div className="flex h-8 items-center gap-3 px-1 text-sm tabular-nums short:h-7">
        {running && parts ? (
          <>
            <span className="truncate font-medium">{partLabel(running)}</span>
            <span className="text-muted-foreground ml-auto shrink-0">{Math.round(parts.share * 100)}%</span>
            <span className="sr-only" aria-live="polite">
              {`Đã đọc ${Math.floor(parts.share * 4) * 25}%`}
            </span>
          </>
        ) : (
          <>
            <span id="speak-hint" className={cn("truncate", tooLong ? "text-destructive font-medium" : "text-muted-foreground")}>
              {tooLong ? limit : (blocked ?? count + estimate)}
            </span>
            {onSpeakFromCursor && !running && (
              <Button variant="ghost" size="sm" className="ml-auto" onClick={onSpeakFromCursor}>
                <TextAlignLeftIcon /> Đọc từ con trỏ
              </Button>
            )}
          </>
        )}
      </div>

      <div className="bg-surface-elevated flex items-center gap-2 rounded-full border p-1.5 shadow-(--shadow-elevated)">
        <button
          type="button"
          disabled={!voice}
          onClick={onShowVoice}
          aria-label={voice ? `Giọng đang dùng: ${voice.name}. Tới giọng này trong danh sách` : "Chưa có giọng"}
          title={voice && `${voice.name}. Bấm để tới giọng này trong danh sách`}
          className={cn(
            "hover:bg-muted/70 focus-visible:ring-ring/50 flex min-w-0 cursor-pointer items-center gap-2.5 rounded-full text-left transition-colors duration-150 outline-none focus-visible:ring-3 disabled:cursor-default @min-[26rem]/sheet:pr-4",
            parts ? "shrink-0" : "mr-auto",
          )}
        >
          {voice ? <VoiceAvatar voice={voice} className="size-11" /> : <span className="bg-muted size-11 shrink-0 rounded-full" />}
          {voice && (
            <span className={cn("hidden min-w-0", parts ? "@min-[38rem]/sheet:block" : "@min-[26rem]/sheet:block")}>
              <span className="block truncate leading-snug font-medium">{voice.name}</span>
              <span className="text-muted-foreground block truncate text-xs">{describeBriefly(voice)}</span>
            </span>
          )}
        </button>

        {running && parts ? (
          <>
            <StudioProgress value={parts.share} label="Tiến độ đọc" className="mx-2 min-w-0 flex-1" />
            <Button ref={mainButton} variant="outline" className={MAIN_BUTTON} disabled={running.cancelling} onClick={onCancel}>
              {running.cancelling ? <SpinnerIcon className="size-5 animate-spin" /> : <XIcon className="size-5" />}
              {running.cancelling ? "Đang hủy" : "Hủy"}
            </Button>
          </>
        ) : (
          <>
            <SpeedChoice speed={speed} onChange={onSpeedChange} disabled={running !== null} />
            <Button
              ref={mainButton}
              className={MAIN_BUTTON}
              title="Ctrl + Enter"
              disabled={running !== null || blocked !== null || tooLong}
              onClick={onSpeak}
              aria-label={running ? "Đang tạo giọng" : isSelection ? "Đọc phần chọn" : "Đọc"}
              aria-describedby="speak-hint"
            >
              {running ? <SpinnerIcon className="size-5 animate-spin" /> : <SpeakerHighIcon weight="fill" className="size-5" />}
              <span>
                {running ? "Đang tạo" : "Đọc"}
                {(running || isSelection) && <span className={ROOMY}>{running ? " giọng" : " phần chọn"}</span>}
              </span>
              {!running && !isSelection && (
                <Kbd className="border-primary-foreground/20 bg-primary-foreground/10 text-primary-foreground/85 hidden shadow-none @min-[30rem]/sheet:inline-flex">
                  Ctrl+↵
                </Kbd>
              )}
            </Button>
          </>
        )}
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
