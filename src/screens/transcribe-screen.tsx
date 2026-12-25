import { ArrowLeftIcon, PencilSimpleIcon } from "@phosphor-icons/react";
import { useCallback, useRef, useState } from "react";
import { toast } from "sonner";
import { RenameDialog } from "@/components/rename-dialog";
import { SplitView } from "@/components/split-view";
import { MODELS, TranscribePanel } from "@/components/transcribe-panel";
import { TranscriptActions } from "@/components/transcript-actions";
import { TranscriptLine } from "@/components/transcript-line";
import { TranscriptList } from "@/components/transcript-list";
import { Button } from "@/components/ui/button";
import { useGoHome } from "@/hooks/use-go-home";
import { useStoredState } from "@/hooks/use-stored-state";
import { titleOf, type Transcripts, withLine } from "@/hooks/use-transcripts";
import { type AppStatus, exportText, type SttModel, transcribe } from "@/lib/api";
import { baseName, errorMessage, safeFileName } from "@/lib/format";
import type { SavedTranscript } from "@/lib/saved-api";

const isModel = (value: unknown): value is SttModel => MODELS.some(({ id }) => id === value);

/** One transcription request; kept so it can be repeated. */
interface Job {
  path: string;
  model: SttModel;
}

interface Props {
  active: boolean;
  /** See `useGoHome`. */
  homePresses: number;
  status: AppStatus | null;
  transcripts: Transcripts;
}

export function TranscribeScreen({ active, homePresses, status, transcripts }: Props) {
  const [savedModel, setModel] = useStoredState<SttModel>("sttModel", "vietNote", isModel);
  const [progress, setProgress] = useState<number | null>(null);
  const [result, setResult] = useState<SavedTranscript | null>(null);
  const [job, setJob] = useState<Job | null>(null);
  const [error, setError] = useState<string | null>(null);
  // The saved model may have been removed since.
  const installed = status?.sttInstalled;
  const model = !installed || installed.includes(savedModel) ? savedModel : (installed[0] ?? savedModel);
  const busy = progress !== null;
  const fullText = result?.segments.map((s) => s.text).filter(Boolean).join("\n") ?? "";
  const [renaming, setRenaming] = useState(false);

  useGoHome(homePresses, () => setResult(null));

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
    <div className="flex h-full flex-col">
      <h1 className="px-7 pt-7 pb-4 text-2xl short:pt-4 short:pb-3">Speech to Text</h1>
      <div className="min-h-0 flex-1">
        <SplitView
          id="transcribe"
          label="Chép tệp mới và bản đang mở"
          narrow="around"
          side={
            <div className="contents @min-[62rem]/screen:flex @min-[62rem]/screen:flex-col @min-[62rem]/screen:gap-5 @min-[62rem]/screen:px-6 @min-[62rem]/screen:pt-1 @min-[62rem]/screen:pb-7">
              <TranscribePanel
                active={active}
                status={status}
                model={model}
                onModel={setModel}
                path={job?.path}
                progress={progress}
                error={error}
                onPick={(path) => void run({ path, model })}
                onRetry={() => job && void run({ path: job.path, model })}
              />
              {result && (
                <TranscriptActions
                  transcript={result}
                  model={model}
                  busy={busy}
                  empty={!fullText}
                  onCopy={() => void copy()}
                  onSave={() => void save(safeFileName(titleOf(result)))}
                  onAgain={() => void run({ path: result.path, model })}
                />
              )}
            </div>
          }
        >
          <div className="flex h-full flex-col px-7">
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
                </div>
                {result.segments.length === 0 && <p>Không nghe thấy lời nói trong tệp này.</p>}
                <ol className="selectable min-h-0 flex-1 overflow-y-auto pb-4">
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
              </>
            )}
          </div>
        </SplitView>
      </div>
    </div>
  );
}
