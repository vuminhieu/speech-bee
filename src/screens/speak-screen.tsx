import { FileTextIcon } from "@phosphor-icons/react";
import { useRef, useState } from "react";
import { toast } from "sonner";
import { SpeechControls } from "@/components/speech-controls";
import { MAX_SPEED, MIN_SPEED } from "@/components/speed-choice";
import { SplitView } from "@/components/split-view";
import { TakesPanel } from "@/components/takes-panel";
import { TaskError } from "@/components/task-error";
import { type TextRange, TextSheet } from "@/components/text-sheet";
import { VoicePicker } from "@/components/voice-picker";
import type { Readings } from "@/hooks/use-readings";
import { useSpeech } from "@/hooks/use-speech";
import { useStoredState } from "@/hooks/use-stored-state";
import { type Draft, useTextDraft } from "@/hooks/use-text-draft";
import type { Voices } from "@/hooks/use-voices";
import type { PaneSize } from "@/lib/pane-width";
import { LONG_TEXT_CHARS, MAX_SPEECH_CHARS, sentenceStart } from "@/lib/speech-estimate";

/** Room for one column of voices, or for two when it is dragged wider. */
const VOICES: PaneSize = { unit: "rem", usual: 25, min: 20, max: 36 };
const NOTHING_SELECTED: TextRange = { start: 0, end: 0 };
/** Text that grows by more than this at once was pasted, not typed. */
const PASTED_CHARS = 200;

const isSpeed = (value: unknown): value is number => typeof value === "number" && value >= MIN_SPEED && value <= MAX_SPEED;
const isLong = (text: string) => text.length >= LONG_TEXT_CHARS;

export function SpeakScreen({ active, voices, readings }: { active: boolean; voices: Voices; readings: Readings }) {
  const [draft, setDraft] = useTextDraft();
  const [selection, setSelection] = useState(NOTHING_SELECTED);
  const [expanded, setExpanded] = useState(() => isLong(draft.text));
  const [speed, setSpeed] = useStoredState("speed", 1, isSpeed);
  const [openId, setOpenId] = useState<string | null>(null);
  /** How often the voice in use was looked for in the list. */
  const [voiceSearches, setVoiceSearches] = useState(0);
  const { running, error, speak, cancel } = useSpeech();
  const textarea = useRef<HTMLTextAreaElement>(null);
  const voice = voices.selected;
  const { text } = draft;
  // Files take a moment to open, and the user may type meanwhile.
  const latestDraft = useRef(draft);
  latestDraft.current = draft;
  const [lastRead, setLastRead] = useState("");

  const selected = text.slice(selection.start, selection.end).trim();
  const target = selected || text.trim();
  const fromCursor = selection.start === selection.end ? sentenceStart(text, selection.start) : 0;
  const rest = fromCursor > 0 ? text.slice(fromCursor).trim() : "";

  const blocked = () => {
    if (!voice) return voices.loading ? "Đang mở bộ đọc…" : "Chưa có giọng để đọc";
    return target === "" ? "Nhập văn bản để bắt đầu" : null;
  };

  const read = async (part: string) => {
    if (running || !voice || part === "" || part.length > MAX_SPEECH_CHARS) return;
    setLastRead(part);
    const speech = await speak(part, voice, speed);
    if (!speech?.reading) return;
    await readings.add(speech.reading, { text: part, peaks: speech.clip.peaks }, speech.notSaved);
    setOpenId(speech.reading.id);
  };

  const edit = (next: string) => {
    if (next.length - text.length > PASTED_CHARS && isLong(next)) setExpanded(true);
    setDraft({ text: next, fileName: next === "" ? null : draft.fileName });
  };

  const show = (next: Draft) => {
    setDraft(next);
    setSelection(NOTHING_SELECTED);
    setExpanded(isLong(next.text));
    // Start at the top, not at the end where the browser puts the cursor.
    requestAnimationFrame(() => {
      textarea.current?.focus();
      textarea.current?.setSelectionRange(0, 0);
      textarea.current?.scrollTo({ top: 0 });
    });
  };

  const replace = (next: Draft, message: string) => {
    const previous = latestDraft.current;
    show(next);
    toast(message, previous.text.trim() === "" ? {} : { action: { label: "Hoàn tác", onClick: () => show(previous) } });
  };

  return (
    <SplitView id="speak" label="Giọng đọc" narrow="keep" size={VOICES} side={<VoicePicker voices={voices} searches={voiceSearches} />}>
      <section className="flex h-full min-h-0 flex-col p-7 pb-5 short:pt-4">
        <div className="mb-4 flex items-baseline justify-between gap-5 short:mb-2">
          <h1 className="shrink-0 text-2xl">Text to Speech</h1>
          {draft.fileName && (
            <span className="text-muted-foreground flex min-w-0 items-center gap-1.5 text-sm" title={draft.fileName}>
              <FileTextIcon className="size-4 shrink-0" />
              <span className="truncate">{draft.fileName}</span>
            </span>
          )}
        </div>
        <div className="flex min-h-0 flex-[4_1_0] flex-col">
          <TextSheet
            active={active}
            textarea={textarea}
            draft={draft}
            onEdit={edit}
            onReplace={replace}
            onSelect={setSelection}
            onSubmit={() => void read(target)}
            expanded={expanded}
            onToggleExpanded={readings.takes.length > 0 ? () => setExpanded(!expanded) : undefined}
          >
            <SpeechControls
              voice={voice}
              onShowVoice={() => setVoiceSearches((count) => count + 1)}
              chars={target.length}
              isSelection={selected !== ""}
              blocked={blocked()}
              running={running}
              speed={speed}
              onSpeedChange={setSpeed}
              onSpeak={() => void read(target)}
              onSpeakFromCursor={voice && rest !== "" && rest.length <= MAX_SPEECH_CHARS ? () => void read(rest) : undefined}
              onCancel={cancel}
            />
          </TextSheet>
        </div>
        {error && (
          <div className="mt-3">
            <TaskError message={error} onRetry={running ? undefined : () => void read(lastRead)} />
          </div>
        )}
        <TakesPanel
          readings={readings}
          openId={openId}
          setOpenId={setOpenId}
          currentText={text}
          onReuseText={(next) => replace({ text: next, fileName: null }, "Đã thay văn bản đang nhập")}
          listHidden={expanded}
          onShowList={() => setExpanded(false)}
          active={active}
        />
      </section>
    </SplitView>
  );
}
