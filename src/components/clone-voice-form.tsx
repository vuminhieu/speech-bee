import { SpinnerIcon } from "@phosphor-icons/react";
import { useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { AudioFilePicker } from "@/components/audio-file-picker";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { type Range, Waveform } from "@/components/waveform";
import { type Clip, cloneVoice, prepareReference, type Voice } from "@/lib/api";
import { baseName, duration, errorMessage } from "@/lib/format";

/** Reference length the engine accepts, in seconds. */
const MIN_SECONDS = 3;
const MAX_SECONDS = 8;

interface Props {
  active: boolean;
  onCreated: (voice: Voice) => Promise<void>;
}

export function CloneVoiceForm({ active, onCreated }: Props) {
  const [clip, setClip] = useState<Clip | null>(null);
  const [range, setRange] = useState<Range | null>(null);
  const [name, setName] = useState("");
  const [allowed, setAllowed] = useState(false);
  const [busy, setBusy] = useState<"reading" | "creating" | null>(null);
  const [error, setError] = useState<{ message: string; retry?: () => void } | null>(null);

  // Creating goes on while the user looks at something else.
  const visible = useRef(active);
  useEffect(() => void (visible.current = active), [active]);

  const missing = () => {
    if (!range) return "Chưa chọn được đoạn mẫu";
    if (name.trim() === "") return "Cần đặt tên giọng";
    if (!allowed) return "Cần xác nhận người có giọng nói đồng ý";
    return null;
  };

  const pick = async (path: string) => {
    setBusy("reading");
    setError(null);
    try {
      setRange(null);
      setAllowed(false);
      setClip(await prepareReference(path));
      setName(baseName(path));
    } catch (e) {
      setClip(null);
      setError({ message: errorMessage(e), retry: () => void pick(path) });
    } finally {
      setBusy(null);
    }
  };

  const create = async () => {
    // Pressing Enter submits too, so the consent check cannot rely on the disabled button.
    if (!clip || !range || busy !== null || missing() !== null) return;
    setBusy("creating");
    setError(null);
    try {
      const voice = await cloneVoice(name, clip, range.start, range.end);
      setClip(null);
      toast.success(`Đã tạo “${voice.name}”`);
      await onCreated(voice);
    } catch (e) {
      setError({ message: errorMessage(e) });
      if (!visible.current) toast.error(`Chưa tạo được giọng. ${errorMessage(e)}`);
    } finally {
      setBusy(null);
    }
  };

  return (
    <form
      className="flex max-w-2xl flex-col gap-6"
      onSubmit={(e) => {
        e.preventDefault();
        void create();
      }}
    >
      <AudioFilePicker
        active={active}
        disabled={busy !== null}
        label={busy === "reading" ? "Đang đọc tệp…" : clip ? "Chọn tệp khác" : "Chọn hoặc kéo tệp ghi âm vào cửa sổ"}
        hint="WAV, MP3, M4A, MP4, FLAC, OGG. Dài ít nhất 3 giây"
        onPick={(path) => void pick(path)}
      />

      {error && !clip && <TaskError message={error.message} onRetry={error.retry} />}

      {clip && (
        <>
          <div>
            <p className="mb-3">
              Kéo vùng màu vàng tới đoạn nói rõ nhất
              {range && <span className="text-muted-foreground">, đang chọn {duration(range.end - range.start)}</span>}
            </p>
            <Waveform key={clip.path} clip={clip} selection={{ min: MIN_SECONDS, max: MAX_SECONDS, onChange: setRange }} />
          </div>

          <div className="grid gap-2">
            <Label htmlFor="voice-name">Tên giọng</Label>
            <Input
              id="voice-name"
              className="h-10 max-w-xs text-base md:text-base"
              value={name}
              maxLength={40}
              onChange={(e) => setName(e.target.value)}
            />
          </div>

          <Label className="items-start font-normal">
            <Checkbox className="mt-0.5" checked={allowed} onCheckedChange={(value) => setAllowed(value === true)} />
            Người có giọng nói này đồng ý cho tôi dùng giọng của họ
          </Label>

          {/* The submit button is the retry here: it uses the current name and range. */}
          {error && <TaskError message={error.message} />}

          <div className="flex items-center gap-4">
            <Button
              type="submit"
              className="h-11 px-5 text-base"
              disabled={busy !== null || missing() !== null}
              aria-describedby="clone-hint"
            >
              {busy === "creating" && <SpinnerIcon className="size-5 animate-spin" />}
              {busy === "creating" ? "Đang tạo giọng" : "Tạo giọng"}
            </Button>
            <p id="clone-hint" className="text-muted-foreground text-sm">
              {busy === null && missing()}
            </p>
          </div>
        </>
      )}
    </form>
  );
}
