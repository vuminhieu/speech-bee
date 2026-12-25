import { FilmSlateIcon, SpinnerIcon } from "@phosphor-icons/react";
import { useEffect, useRef, useState } from "react";
import { AudioFilePicker } from "@/components/audio-file-picker";
import { DubRecent } from "@/components/dub-recent";
import { DubSettings } from "@/components/dub-settings";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import type { DubbingState } from "@/hooks/use-dubbing";
import type { Voices } from "@/hooks/use-voices";
import { type DubbingSettings, fileUrl, lookAtVideo, type VideoLook } from "@/lib/dubbing-api";
import { baseName, errorMessage, fileSize } from "@/lib/format";
import { roughDuration } from "@/lib/speech-estimate";

export const VIDEO_EXTENSIONS = ["mp4", "m4v", "mov", "mkv", "webm"];

/** The voice made for the channel; others can be chosen. */
const USUAL_VOICE = "giong_kenh_cu";
/** The part of it until the translation is there, from `overall` in `src-tauri/src/dubbing/library.rs`. */
const UNTIL_REVIEW = 0.32;
/** Working time for each second of video, measured with a film of 113 minutes. */
const WORK_PER_SECOND = 0.56;

interface Props {
  active: boolean;
  dubbing: DubbingState;
  voices: Voices;
  /** A video chosen on another screen, or null. */
  given: string | null;
  onTaken: () => void;
  stopForReview: boolean;
  onStopForReview: (stop: boolean) => void;
}

interface Chosen {
  path: string;
  /** Null while the video is being looked at. */
  look: VideoLook | null;
  error: string | null;
}

export function DubSetup({ active, dubbing, voices, given, onTaken, stopForReview, onStopForReview }: Props) {
  const [video, setVideo] = useState<Chosen | null>(null);
  const [chosen, setChosen] = useState<DubbingSettings>({ kind: "film", notes: "", names: [], voice: USUAL_VOICE, originalVoice: "clear" });
  const [creating, setCreating] = useState(false);
  const newest = useRef("");
  const hasVoice = voices.voices.some((voice) => voice.id === chosen.voice);
  const settings = hasVoice ? chosen : { ...chosen, voice: voices.selected?.id ?? "" };

  const pick = async (path: string) => {
    newest.current = path;
    const show = (part: Partial<Chosen>) => newest.current === path && setVideo({ path, look: null, error: null, ...part });
    show({});
    try {
      show({ look: await lookAtVideo(path) });
    } catch (e) {
      show({ error: errorMessage(e) });
    }
  };

  useEffect(() => {
    if (given === null) return;
    void pick(given);
    onTaken();
  }, [given, onTaken]);

  const start = async () => {
    if (!video) return;
    setCreating(true);
    await dubbing.create(video.path, settings, stopForReview);
    setCreating(false);
  };

  const wholeWork = (video?.look?.seconds ?? 0) * WORK_PER_SECOND;

  const picker = { active, disabled: creating, icon: FilmSlateIcon, extensions: VIDEO_EXTENSIONS, fileKind: "Video", onPick: (path: string) => void pick(path) };

  return (
    <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_24rem]">
      <div className="min-h-0 overflow-y-auto px-7 pt-1 pb-7">
        <section aria-label="Video cần lồng tiếng" className="mb-8">
          {video ? (
            <div className="grid grid-cols-[minmax(0,1.4fr)_minmax(0,1fr)] items-center gap-5">
              <div className="relative grid aspect-video place-items-center overflow-hidden rounded-xl bg-black text-white/70">
                {video.look?.picture ? (
                  <img src={fileUrl(video.look.picture)} alt="Một khung hình của video" className="absolute inset-0 size-full object-contain" />
                ) : video.look || video.error ? (
                  <FilmSlateIcon className="size-10" />
                ) : (
                  <SpinnerIcon className="size-8 animate-spin" />
                )}
              </div>
              <div className="min-w-0">
                <p className="text-lg font-semibold break-words">{baseName(video.path)}</p>
                <p className="text-muted-foreground mb-4 text-sm" role="status">
                  {video.look ? `Dài ${roughDuration(video.look.seconds)}, ${fileSize(video.look.bytes)}` : video.error ? "Không dùng được video này" : "Đang xem video…"}
                </p>
                <AudioFilePicker {...picker} label="Đổi video khác" hint="Bấm hoặc kéo vào cửa sổ" className="gap-3 px-3 py-2.5" />
              </div>
              {video.error && (
                <div className="col-span-2">
                  <TaskError message={video.error} />
                </div>
              )}
            </div>
          ) : (
            <AudioFilePicker
              {...picker}
              label="Chọn hoặc kéo video tiếng Anh vào cửa sổ"
              hint="MP4, MOV, MKV, WebM"
              className="min-h-56 flex-col justify-center text-center short:min-h-36"
            />
          )}
        </section>
        <DubRecent
          list={dubbing.list}
          disabled={creating}
          onOpen={(id) => void dubbing.open(id)}
          onRemove={(id, withVideos) => void dubbing.remove(id, withVideos)}
          onTrim={(id) => void dubbing.trim(id)}
          onRename={(id, name) => void dubbing.renameListed(id, name)}
        />
      </div>

      <section aria-label="Cách lồng tiếng" className="flex min-h-0 flex-col border-l">
        <div className="min-h-0 flex-1 overflow-y-auto px-5 pt-1 pb-5">
          <DubSettings settings={settings} voices={voices.voices} onChange={(part) => setChosen((previous) => ({ ...previous, ...part }))} />
        </div>
        <div className="border-t px-5 py-4">
          <label className="mb-3 flex cursor-pointer gap-3">
            <Checkbox className="mt-1" checked={stopForReview} disabled={creating} onCheckedChange={(checked) => onStopForReview(checked === true)} />
            <span>
              <span className="font-medium">Dừng để duyệt bản dịch</span>
              <span className="text-muted-foreground block text-sm">Xem và sửa lời trước khi đọc giọng Việt.</span>
            </span>
          </label>
          <p id="dub-start-hint" className="text-muted-foreground mb-2.5 text-sm">
            {!video?.look
              ? "Chọn video trước đã."
              : stopForReview
                ? `Có bản dịch để duyệt sau ${roughDuration(wholeWork * UNTIL_REVIEW)}. Duyệt xong mất thêm ${roughDuration(wholeWork * (1 - UNTIL_REVIEW))}.`
                : `Mất ${roughDuration(wholeWork)}. Video mới nằm cạnh video gốc.`}
          </p>
          <Button
            className="h-11 w-full text-base"
            aria-describedby="dub-start-hint"
            disabled={!video?.look || !settings.voice || creating}
            onClick={() => void start()}
          >
            {creating ? <SpinnerIcon className="size-5 animate-spin" /> : <FilmSlateIcon weight="fill" className="size-5" />} Bắt đầu lồng tiếng
          </Button>
        </div>
      </section>
    </div>
  );
}
