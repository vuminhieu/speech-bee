import { FileTextIcon } from "@phosphor-icons/react";
import { useRef, useState } from "react";
import { toast } from "sonner";
import { HoneycombVoicePicker } from "@/components/honeycomb-voice-picker";
import { MAX_SPEED, MIN_SPEED, SpeechControls } from "@/components/speech-controls";
import type { Take } from "@/components/take-list";
import { TakesPanel } from "@/components/takes-panel";
import { TaskError } from "@/components/task-error";
import { type TextRange, TextSheet } from "@/components/text-sheet";
import { useSpeech } from "@/hooks/use-speech";
import { useStoredState } from "@/hooks/use-stored-state";
import { type Draft, useTextDraft } from "@/hooks/use-text-draft";
import type { Voices } from "@/hooks/use-voices";
import { LONG_TEXT_CHARS, MAX_SPEECH_CHARS, sentenceStart } from "@/lib/speech-estimate";

const NOTHING_SELECTED: TextRange = { start: 0, end: 0 };
/** Text that grows by more than this at once was pasted, not typed. */
const PASTED_CHARS = 200;

const isSpeed = (value: unknown): value is number => typeof value === "number" && value >= MIN_SPEED && value <= MAX_SPEED;
const isLong = (text: string) => text.length >= LONG_TEXT_CHARS;

export function SpeakScreen({ active, voices }: { active: boolean; voices: Voices }) {
  const [draft, setDraft] = useTextDraft();
  const [selection, setSelection] = useState(NOTHING_SELECTED);
  const [expanded, setExpanded] = useState(() => isLong(draft.text));
  const [speed, setSpeed] = useStoredState("speed", 1, isSpeed);
  const [takes, setTakes] = useState<Take[]>([]);
  const [openPath, setOpenPath] = useState<string | null>(null);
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
    const speech = await speak(part, voice.id, speed);
    if (!speech) return;
    const take: Take = { ...speech, voiceId: voice.id, voiceName: voice.name, speed, text: part, createdAt: new Date() };
    setTakes((previous) => [take, ...previous]);
    setOpenPath(take.clip.path);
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
    <div className="grid h-full grid-cols-[minmax(0,1fr)_25rem]">
      <section className="flex min-h-0 flex-col p-7 pb-5 short:pt-4">
        <div className="mb-4 flex items-baseline justify-between gap-5 short:mb-2">
          <h1 className="shrink-0 text-2xl">Đọc văn bản</h1>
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
            onToggleExpanded={takes.length > 0 ? () => setExpanded(!expanded) : undefined}
          >
            <SpeechControls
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
          takes={takes}
          setTakes={setTakes}
          openPath={openPath}
          setOpenPath={setOpenPath}
          currentText={text}
          onReuseText={(next) => replace({ text: next, fileName: null }, "Đã thay văn bản đang nhập")}
          listHidden={expanded}
          onShowList={() => setExpanded(false)}
          active={active}
        />
      </section>

      <div className="flex min-h-0 flex-col border-l">
        <HoneycombVoicePicker {...voices} />
      </div>
    </div>
  );
}
