import { ArrowLeftIcon, ArrowsClockwiseIcon, CopyIcon, DownloadSimpleIcon, PencilSimpleIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useCallback, useRef, useState } from "react";
import { toast } from "sonner";
import { AudioFilePicker } from "@/components/audio-file-picker";
import { StudioProgress } from "@/components/motion-primitives";
import { RenameDialog } from "@/components/rename-dialog";
import { TaskError } from "@/components/task-error";
import { TranscriptLine } from "@/components/transcript-line";
import { TranscriptList } from "@/components/transcript-list";
import { Button } from "@/components/ui/button";
import { useStoredState } from "@/hooks/use-stored-state";
import { titleOf, type Transcripts, withLine } from "@/hooks/use-transcripts";
import { type AppStatus, exportText, type SttModel, transcribe } from "@/lib/api";
import { baseName, clock, duration, errorMessage, safeFileName } from "@/lib/format";
import type { SavedTranscript } from "@/lib/saved-api";

const MODELS: { id: SttModel; name: string; hint: string }[] = [
  { id: "vietNote", name: "VietNote", hint: "Chính xác hơn, nhất là khi lẫn tiếng Anh" },
  { id: "vietAsr", name: "viet-asr", hint: "Nhẹ hơn, dùng để so kết quả khi cần" },
];

const isModel = (value: unknown): value is SttModel => MODELS.some(({ id }) => id === value);

/** One transcription request; kept so it can be repeated. */
interface Job {
  path: string;
  model: SttModel;
}

interface Props {
  active: boolean;
  status: AppStatus | null;
  transcripts: Transcripts;
}

export function TranscribeScreen({ active, status, transcripts }: Props) {
  const [savedModel, setModel] = useStoredState<SttModel>("sttModel", "vietNote", isModel);
  const [progress, setProgress] = useState<number | null>(null);
  const [result, setResult] = useState<SavedTranscript | null>(null);
  const [job, setJob] = useState<Job | null>(null);
  const [error, setError] = useState<string | null>(null);
  // The saved model may have been removed since.
  const installed = status?.sttInstalled;
  const model = !installed || installed.includes(savedModel) ? savedModel : (installed[0] ?? savedModel);
  const modelName = (id: SttModel) => MODELS.find((m) => m.id === id)?.name;
  const busy = progress !== null;
  const fullText = result?.segments.map((s) => s.text).filter(Boolean).join("\n") ?? "";
  const [renaming, setRenaming] = useState(false);

  /** The user went on to read another one while this one was made. */
  const reading = useRef(false);

  const run = async (next: Job) => {
    setJob(next);
    setProgress(0);
    reading.current = false;
    setError(null);
    try {
      const { notSaved, ...transcript } = await transcribe(next.path, next.model, setProgress);
      const listed = transcripts.add(transcript, notSaved);
      if (reading.current) toast.success(`Đã chép xong “${baseName(next.path)}”, xem trong danh sách`);
      else setResult(listed);
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setProgress(null);
    }
  };

  const open = async (id: string) => {
    try {
      setResult(await transcripts.open(id));
      reading.current = true;
      setError(null);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  /** Shows the correction at once. What could not be saved is taken back. */
  const { changeLine } = transcripts;
  const openId = result?.id;
  const correct = useCallback(
    async (index: number, text: string) => {
      if (openId === undefined) return;
      let before = "";
      const put = (words: string) => setResult((shown) => (shown?.id === openId ? withLine(shown, index, words) : shown));
      setResult((shown) => {
        if (shown?.id !== openId) return shown;
        before = shown.segments[index]?.text ?? "";
        return withLine(shown, index, text);
      });
      if (!(await changeLine(openId, index, text))) put(before);
    },
    [openId, changeLine],
  );

  const rename = async (name: string) => {
    if (!result || !(await transcripts.rename(result.id, name))) return;
    setResult((shown) => (shown?.id === result.id ? { ...shown, name: name || null } : shown));
  };

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(fullText);
      toast.success("Đã sao chép văn bản");
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  const save = async (name: string) => {
    try {
      if (await exportText(fullText, `${name}.txt`)) toast.success("Đã lưu văn bản");
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  return (
    <div className="flex h-full flex-col p-7">
      <h1 className="mb-4 text-2xl">Chép lời từ tệp</h1>
      <div className="grid grid-cols-2 gap-4">
        <AudioFilePicker
          active={active}
          disabled={busy}
          label="Chọn hoặc kéo tệp vào cửa sổ"
          hint="WAV, MP3, M4A, MP4, FLAC, OGG"
          onPick={(path) => void run({ path, model })}
        />
        <fieldset className="grid gap-2" disabled={busy}>
          <legend className="sr-only">Bộ nhận dạng</legend>
          {MODELS.map(({ id, name, hint }) => {
            const missing = status !== null && !status.sttInstalled.includes(id);
            const activeModel = model === id;
            return (
              <label
                key={id}
                className={cn(
                  "has-focus-visible:ring-ring/50 flex cursor-pointer items-center gap-3 rounded-xl border px-3.5 py-2.5 transition-[background-color,border-color,box-shadow] duration-150 has-focus-visible:ring-3",
                  activeModel
                    ? "bg-accent/85 text-accent-foreground border-ring/40 shadow-2xs"
                    : "bg-background/45 border-border/80 hover:bg-muted/70",
                  missing && "cursor-not-allowed opacity-50",
                )}
              >
                <input
                  type="radio"
                  name="model"
                  className="accent-ring size-4"
                  checked={activeModel}
                  disabled={missing}
                  onChange={() => setModel(id)}
                />
                <span className="min-w-0 flex-1">
                  <span className="flex items-center gap-2 font-medium">
                    {name}
                    <span className="bg-background/70 text-muted-foreground rounded-full px-2 py-0.5 text-[0.7rem] font-normal">
                      {id === "vietNote" ? "Khuyên dùng" : "Nhẹ"}
                    </span>
                  </span>
                  <span className="block text-sm opacity-80">{missing ? "Chưa tải mô hình này" : hint}</span>
                </span>
              </label>
            );
          })}
        </fieldset>
      </div>

      <div className="mt-6 flex min-h-0 flex-1 flex-col border-t pt-5">
        {busy && job && (
          <div className="bg-surface-elevated studio-surface mb-5 rounded-xl border p-4">
            <div className="mb-2 flex items-baseline justify-between gap-3">
              <p className="truncate font-medium">
                {progress === 0 ? `Đang mở “${baseName(job.path)}”…` : `Đang chép “${baseName(job.path)}”`}
              </p>
              {progress > 0 && <span className="text-ring text-sm font-semibold tabular-nums">{Math.round(progress * 100)}%</span>}
            </div>
            <StudioProgress value={progress === 0 ? null : progress} label={`Tiến độ chép ${baseName(job.path)}`} size="md" />
          </div>
        )}
        {error && job && (
          <div className="mb-5">
            <TaskError message={`${baseName(job.path)}: ${error}`} onRetry={() => void run({ path: job.path, model })} />
          </div>
        )}
        {!result && <TranscriptList transcripts={transcripts} onOpen={(id) => void open(id)} />}
        {result && (
          <>
            <div className="mb-3 flex items-center gap-2">
              <Button variant="ghost" size="icon" aria-label="Về danh sách đã chép" title="Về danh sách đã chép" onClick={() => setResult(null)}>
                <ArrowLeftIcon />
              </Button>
              <h2 className="truncate text-lg" title={result.path}>
                {titleOf(result)}
              </h2>
              <Button variant="ghost" size="icon" aria-label="Đổi tên bản chép" title="Đổi tên" onClick={() => setRenaming(true)}>
                <PencilSimpleIcon />
              </Button>
              <span className="text-muted-foreground mr-auto shrink-0 text-sm">
                dài {clock(result.audioSeconds)}, {modelName(result.model)} chép trong {duration(result.elapsedSeconds)}
              </span>
              {!busy && result.model !== model && (
                <Button
                  variant="outline"
                  disabled={!result.sourceExists}
                  onClick={() => void run({ path: result.path, model })}
                >
                  <ArrowsClockwiseIcon /> Chép lại bằng {modelName(model)}
                </Button>
              )}
              <Button variant="ghost" disabled={!fullText} onClick={() => void copy()}>
                <CopyIcon /> Sao chép
              </Button>
              <Button variant="ghost" disabled={!fullText} onClick={() => void save(safeFileName(titleOf(result)))}>
                <DownloadSimpleIcon /> Lưu tệp TXT
              </Button>
            </div>
            {!result.sourceExists && (
              <p className="text-muted-foreground mb-3 text-sm">Tệp gốc không còn ở chỗ cũ, nên không chép lại được. Lời đã chép vẫn dùng được.</p>
            )}
            <ol className="selectable min-h-0 flex-1 overflow-y-auto">
              {result.segments.map((segment, index) => (
                <TranscriptLine key={`${result.id} ${index}`} index={index} segment={segment} onChange={correct} />
              ))}
            </ol>
            {renaming && (
              <RenameDialog
                title="Đổi tên bản chép"
                name={result.name ?? ""}
                usual={baseName(result.path)}
                onClose={() => setRenaming(false)}
                onRename={(name) => void rename(name)}
              />
            )}
            {result.segments.length === 0 && <p>Không nghe thấy lời nói trong tệp này.</p>}
          </>
        )}
      </div>
    </div>
  );
}
