import { cn } from "cn";
import { AudioFilePicker } from "@/components/audio-file-picker";
import { StudioProgress } from "@/components/motion-primitives";
import { TaskError } from "@/components/task-error";
import type { AppStatus, SttModel } from "@/lib/api";
import { baseName } from "@/lib/format";

export const MODELS: { id: SttModel; name: string; hint: string }[] = [
  { id: "vietNote", name: "VietNote", hint: "Chính xác hơn, nhất là khi lẫn tiếng Anh" },
  { id: "vietAsr", name: "viet-asr", hint: "Nhẹ hơn, dùng để so kết quả khi cần" },
];

interface Props {
  active: boolean;
  status: AppStatus | null;
  model: SttModel;
  onModel: (model: SttModel) => void;
  /** The file being transcribed, or the one that failed. */
  path: string | undefined;
  /** 0 to 1 while a file is transcribed. */
  progress: number | null;
  error: string | null;
  onPick: (path: string) => void;
  onRetry: () => void;
}

/** Everything about making a new transcript: the file, what listens to it, and how far it is. */
export function TranscribePanel({ active, status, model, onModel, path, progress, error, onPick, onRetry }: Props) {
  const busy = progress !== null;
  const file = path === undefined ? "" : baseName(path);
  return (
    <section aria-label="Chép tệp mới" className="order-first grid gap-4 px-7 pb-4 @min-[62rem]/screen:order-none @min-[62rem]/screen:p-0">
      <div className="grid grid-cols-2 gap-4 @min-[62rem]/screen:grid-cols-1">
        <AudioFilePicker
          active={active}
          disabled={busy}
          label="Chọn hoặc kéo tệp vào cửa sổ"
          hint="WAV, MP3, M4A, MP4, FLAC, OGG"
          className="@min-[62rem]/screen:min-h-44 @min-[62rem]/screen:flex-col @min-[62rem]/screen:justify-center @min-[62rem]/screen:text-center"
          onPick={onPick}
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
                  onChange={() => onModel(id)}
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
      {busy && (
        <div className="bg-surface-elevated studio-surface rounded-xl border p-4">
          <div className="mb-2 flex items-baseline justify-between gap-3">
            <p className="truncate font-medium" title={file}>
              {progress === 0 ? `Đang mở “${file}”…` : `Đang chép “${file}”`}
            </p>
            {progress > 0 && <span className="text-ring text-sm font-semibold tabular-nums">{Math.round(progress * 100)}%</span>}
          </div>
          <StudioProgress value={progress === 0 ? null : progress} label={`Tiến độ chép ${file}`} size="md" />
        </div>
      )}
      {error && <TaskError message={`${file}: ${error}`} onRetry={onRetry} />}
    </section>
  );
}
