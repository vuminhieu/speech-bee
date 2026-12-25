import { FilmSlateIcon, SpinnerIcon } from "@phosphor-icons/react";
import { useRef, useState } from "react";
import { AudioFilePicker } from "@/components/audio-file-picker";
import { DubChineseTools } from "@/components/dub-chinese-tools";
import { DubRecent } from "@/components/dub-recent";
import { DubSettings } from "@/components/dub-settings";
import { SegmentedChoice } from "@/components/segmented-choice";
import { SplitView } from "@/components/split-view";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import type { DubbingState } from "@/hooks/use-dubbing";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import type { Voices } from "@/hooks/use-voices";
import { hasSubtitles, hasVoice, workSeconds } from "@/lib/dub-result";
import { type DubbingLanguage, type DubbingSettings, fileUrl, LANGUAGE_NAMES, lookAtVideo, type VideoLook } from "@/lib/dubbing-api";
import { baseName, errorMessage, fileSize } from "@/lib/format";
import type { PaneSize } from "@/lib/pane-width";
import type { DubbingChoices } from "@/lib/settings";
import { roughDuration } from "@/lib/speech-estimate";
import { dubbingVoice } from "@/lib/voice-list";

const OPTIONS: PaneSize = { unit: "rem", usual: 24, min: 20, max: 32 };

const LANGUAGES = (["english", "chinese"] as const).map((id) => ({ id, name: LANGUAGE_NAMES[id] }));

export const VIDEO_EXTENSIONS = ["mp4", "m4v", "mov", "mkv", "webm"];

interface Props {
  active: boolean;
  dubbing: DubbingState;
  chineseTools: DubbingToolsState;
  voices: Voices;
  /** Id of the voice the user chose for new dubbings. */
  usualVoice: string | null;
  /** What the last new dubbing was started with. */
  usualChoices: DubbingChoices;
  onChoices: (choices: DubbingChoices) => void;
  stopForReview: boolean;
  onStopForReview: (stop: boolean) => void;
}

interface Chosen {
  path: string;
  /** Null while the video is being looked at. */
  look: VideoLook | null;
  error: string | null;
}

export function DubSetup({ active, dubbing, chineseTools, voices, usualVoice, usualChoices, onChoices, stopForReview, onStopForReview }: Props) {
  const [video, setVideo] = useState<Chosen | null>(null);
  const [chosen, setChosen] = useState<DubbingSettings>({ ...usualChoices, notes: "", names: [], voice: "" });
  /** Null until it is chosen, for each video anew: with the wrong one the whole work is for nothing. */
  const [language, setLanguage] = useState<DubbingLanguage | null>(null);
  const [creating, setCreating] = useState(false);
  const newest = useRef("");
  // Empty until one is chosen for this video.
  const isThere = voices.voices.some((voice) => voice.id === chosen.voice);
  const settings = isThere ? chosen : { ...chosen, voice: dubbingVoice(voices.voices, usualVoice, voices.selected)?.id ?? "" };

  const pick = async (path: string) => {
    newest.current = path;
    setLanguage(null);
    const show = (part: Partial<Chosen>) => newest.current === path && setVideo({ path, look: null, error: null, ...part });
    show({});
    try {
      show({ look: await lookAtVideo(path) });
    } catch (e) {
      show({ error: errorMessage(e) });
    }
  };

  const start = async () => {
    if (!video || !language) return;
    setCreating(true);
    const { kind, originalVoice, adds, burnSubtitles } = settings;
    onChoices({ kind, originalVoice, adds, burnSubtitles });
    await dubbing.create(video.path, language, settings, stopForReview);
    setCreating(false);
  };

  const readAloud = hasVoice(settings.adds);
  const work = workSeconds(video?.look?.seconds ?? 0, settings.adds, settings.burnSubtitles, language ?? "english");
  const lacksModels = language === "chinese" && (!chineseTools.status || chineseTools.needed);

  const picker = { active, disabled: creating, icon: FilmSlateIcon, extensions: VIDEO_EXTENSIONS, fileKind: "Video", onPick: (path: string) => void pick(path) };

  return (
    <div className="animate-scene-enter min-h-0 flex-1">
      <SplitView
        id="dub"
        label="Tùy chọn cho video"
        narrow="keep"
        size={OPTIONS}
        side={
          <div className="flex min-h-0 flex-1 flex-col">
            <div className="min-h-0 flex-1 overflow-y-auto px-5 pt-1 pb-5">
              <DubSettings language={language} settings={settings} voices={voices.voices} onChange={(part) => setChosen((previous) => ({ ...previous, ...part }))} />
            </div>
            <div className="border-t px-5 py-4">
              <label className="mb-3 flex cursor-pointer gap-3">
                <Checkbox className="mt-1" checked={stopForReview} disabled={creating} onCheckedChange={(checked) => onStopForReview(checked === true)} />
                <span>
                  <span className="font-medium">Dừng để duyệt bản dịch</span>
                  <span className="text-muted-foreground block text-sm">{readAloud ? "Xem và sửa lời trước khi đọc giọng Việt." : "Xem và sửa phụ đề trước khi ghi video."}</span>
                </span>
              </label>
              <p id="dub-start-hint" className="text-muted-foreground mb-2.5 text-sm">
                {!video?.look
                  ? "Chọn video trước đã."
                  : !language
                    ? "Chọn tiếng gốc của video trước đã."
                    : lacksModels
                      ? "Tải mô hình tiếng Trung trước đã."
                  : stopForReview
                    ? `Có bản dịch để duyệt sau ${roughDuration(work.untilReview)}. Duyệt xong mất thêm ${roughDuration(work.all - work.untilReview)}.`
                    : `Mất ${roughDuration(work.all)}. Video mới nằm cạnh video gốc.`}
              </p>
              <Button
                className="h-11 w-full text-base"
                aria-describedby="dub-start-hint"
                disabled={!video?.look || !language || lacksModels || (readAloud && !settings.voice) || creating}
                onClick={() => void start()}
              >
                {creating ? <SpinnerIcon className="size-5 animate-spin" /> : <FilmSlateIcon weight="fill" className="size-5" />} {readAloud ? "Bắt đầu lồng tiếng" : "Bắt đầu làm vietsub"}
              </Button>
            </div>
          </div>
        }
      >
        <div className="h-full overflow-y-auto px-7 pt-1 pb-7">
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
                {video.look && (
                  <div className="col-span-2 grid max-w-xl gap-3">
                    {video.look.isHdr && hasSubtitles(settings.adds) && settings.burnSubtitles && (
                      <p className="text-muted-foreground text-sm">
                        Video này là HDR. Khi in phụ đề, màu được đổi về màu thường để xem đúng ở mọi nơi. Muốn giữ HDR thì chọn phụ đề là “Lớp rời”.
                      </p>
                    )}
                    <SegmentedChoice label="Tiếng gốc trong video" options={LANGUAGES} value={language} onChange={setLanguage} />
                    {language === "chinese" && <DubChineseTools tools={chineseTools} />}
                  </div>
                )}
              </div>
            ) : (
              <AudioFilePicker
                {...picker}
                label="Chọn hoặc kéo video tiếng Anh, tiếng Trung vào cửa sổ"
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
      </SplitView>
    </div>
  );
}
