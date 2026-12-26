import { ArrowLeftIcon, ArrowRightIcon, FileTextIcon, FilmSlateIcon, QueueIcon, SpinnerIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { AudioFilePicker, FilePickButton } from "@/components/audio-file-picker";
import { DubChineseTools } from "@/components/dub-chinese-tools";
import { DubQueuePanel } from "@/components/dub-queue";
import { DubRecent } from "@/components/dub-recent";
import { ResultCards, SubtitleForm } from "@/components/dub-result";
import { DubSample, type ShownVideo } from "@/components/dub-sample";
import { DubTranslationOptions, DubVoiceOptions, OPTION_GROUPS } from "@/components/dub-settings";
import { DubSubtitleFile } from "@/components/dub-subtitle-file";
import { DubVideos } from "@/components/dub-videos";
import { DubWaiting } from "@/components/dub-waiting";
import { LookChoices } from "@/components/dub-look";
import { OptionSection } from "@/components/option-section";
import { SegmentedChoice } from "@/components/segmented-choice";
import { SplitView } from "@/components/split-view";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import type { DubbingState } from "@/hooks/use-dubbing";
import type { DubbingQueueState } from "@/hooks/use-dubbing-queue";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { useGoHome } from "@/hooks/use-go-home";
import type { Voices } from "@/hooks/use-voices";
import { DUB_PICTURE_HEIGHT } from "@/lib/dub-layout";
import { lookToKeep } from "@/lib/dub-look";
import { isSubtitleFile, skippedText, videosBeside } from "@/lib/dub-drop";
import { hasWork, inOrder, toReview } from "@/lib/dub-queue";
import { videosIn } from "@/lib/dub-queue-api";
import { hasSubtitles, hasVoice, workSeconds } from "@/lib/dub-result";
import { describeSubtitleFile, describeSubtitles, describeTranslation, describeVoiceChoice } from "@/lib/dub-summary";
import { type DubbingLanguage, type DubbingSettings, LANGUAGE_NAMES, lookAtVideo, subtitlesAreVietnamese, type SubtitleSource } from "@/lib/dubbing-api";
import { baseName, errorMessage, fileName, fileSize } from "@/lib/format";
import type { PaneSize } from "@/lib/pane-width";
import type { DubbingChoices } from "@/lib/settings";
import { roughDuration } from "@/lib/speech-estimate";
import { dubbingVoice } from "@/lib/voice-list";

const OPTIONS: PaneSize = { unit: "rem", usual: 26, min: 22, max: 34 };

const LANGUAGES = (["english", "chinese"] as const).map((id) => ({ id, name: LANGUAGE_NAMES[id] }));

export const VIDEO_EXTENSIONS = ["mp4", "m4v", "mov", "mkv", "webm"];

interface Props {
  /** Another page of the screen is shown. What was chosen here is kept meanwhile. */
  hidden: boolean;
  active: boolean;
  /** See `useGoHome`. */
  homePresses: number;
  /** Told under the title, when something went wrong. */
  notice: ReactNode;
  dubbing: DubbingState;
  queue: DubbingQueueState;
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

type Section = "subtitles" | "voice" | "translation" | "file";

/** Below this height an open part would push the others out of sight. */
const ROOMY = 800;

/** The first page with all videos, and the one where a new video is prepared. */
export function DubSetup({ hidden, active, homePresses, notice, dubbing, queue, chineseTools, voices, usualVoice, usualChoices, onChoices, stopForReview, onStopForReview }: Props) {
  /** Several are made one after the other, all with the same options. */
  const [videos, setVideos] = useState<string[]>([]);
  /** The one of them whose picture is shown. */
  const [shown, setShown] = useState<ShownVideo | null>(null);
  /** The first page is looked at while videos are chosen. They and their options are kept. */
  const [away, setAway] = useState(false);
  const [section, setSection] = useState<Section | null>(() => (window.innerHeight >= ROOMY ? "subtitles" : null));
  /** The others are translated when the user approved the first one. Off by default: most series have their names saved. */
  const [afterFirst, setAfterFirst] = useState(false);
  const [chosen, setChosen] = useState<DubbingSettings>({ ...usualChoices, notes: "", names: [], voice: "" });
  /** Null until it is chosen, for each video anew: with the wrong one the whole work is for nothing. */
  const [language, setLanguage] = useState<DubbingLanguage | null>(null);
  /** For the video that is chosen now. */
  const [subtitles, setSubtitles] = useState<SubtitleSource | null>(null);
  const [creating, setCreating] = useState(false);
  const newest = useRef("");
  // Empty until one is chosen for this video.
  const isThere = voices.voices.some((voice) => voice.id === chosen.voice);
  const settings = isThere ? chosen : { ...chosen, voice: dubbingVoice(voices.voices, usualVoice, voices.selected)?.id ?? "" };

  const show = async (path: string) => {
    newest.current = path;
    const tell = (part: Partial<ShownVideo>) => newest.current === path && setShown({ path, look: null, error: null, ...part });
    tell({});
    try {
      tell({ look: await lookAtVideo(path) });
    } catch (e) {
      tell({ error: errorMessage(e) });
    }
  };

  const choose = (next: string[]) => {
    setVideos(next);
    if (next.length === 0) {
      newest.current = "";
      setShown(null);
    } else if (!shown || !next.includes(shown.path)) void show(next[0]);
  };

  /** Names, notes and voice belong to the videos they were chosen for. */
  const forget = () => setChosen(({ kind, originalVoice, adds, burnSubtitles, look }) => ({ kind, originalVoice, adds, burnSubtitles, look: lookToKeep(look), notes: "", names: [], voice: "" }));

  const pick = (path: string) => {
    // On the first page a new video starts anew. Beside the options it takes the place of the other.
    if (away) forget();
    setLanguage(null);
    setSubtitles(null);
    setAway(false);
    setVideos([path]);
    // Again also when it is the same one: the file may be another by now.
    void show(path);
  };

  /** Subtitles that were dropped, with the videos that were found with them or without any. */
  const takeSubtitles = async (path: string, found: string[]) => {
    const vietnamese = await subtitlesAreVietnamese(path);
    // Without a video of its own it is for the one that is being prepared, else for the one of the same name.
    const chosen = found.length > 0 ? found : !away && videos.length > 0 ? videos : (await videosIn(videosBeside(path, VIDEO_EXTENSIONS))).videos.slice(0, 1);
    if (chosen.length === 0) {
      toast.error("Hãy chọn video trước, rồi thả tệp phụ đề vào.");
      return;
    }
    if (found.length === 0 && chosen !== videos) pick(chosen[0]);
    const isOne = chosen.length === 1;
    // Several videos have one file each, which is looked for beside them.
    setSubtitles({ path: isOne ? path : null, vietnamese });
    setSection("file");
    toast.success(isOne ? `Dùng phụ đề ${vietnamese ? "tiếng Việt" : "tiếng gốc"} ${fileName(path)}` : "Mỗi video sẽ dùng tệp phụ đề cùng tên nằm cạnh nó");
  };

  const pickMany = async (dropped: string[]) => {
    const adds = videos.length > 1 && !away;
    const [subtitleFile] = dropped.filter(isSubtitleFile);
    const paths = dropped.filter((path) => !isSubtitleFile(path));
    try {
      const { videos: usable, skipped } = await videosIn(paths);
      if (skipped.length > 0) toast.warning(skippedText(skipped), { duration: 15_000 });
      const found = inOrder([...(adds ? videos : []), ...usable]);
      if (paths.length === 0) {
        // Only subtitles.
      } else if (found.length === 0) toast.error("Không thấy video MP4, MOV, MKV hay WebM nào trong những gì bạn chọn.");
      else if (found.length === 1) pick(found[0]);
      else {
        if (away) forget();
        if (!adds) {
          setLanguage(null);
          setSubtitles(null);
        }
        setAway(false);
        choose(found);
      }
      if (subtitleFile) await takeSubtitles(subtitleFile, paths.length === 0 ? [] : found);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  // While they are added it is too late to leave them out.
  useGoHome(homePresses, () => !creating && setAway(true));

  const isHome = videos.length === 0 || away;
  const title = useRef<HTMLHeadingElement>(null);
  const seenHome = useRef(isHome);
  useEffect(() => {
    if (seenHome.current === isHome) return;
    seenHome.current = isHome;
    // The button that led here is gone.
    if (active && !hidden) title.current?.focus();
  }, [isHome, active, hidden]);

  const many = videos.length > 1;
  const video = many ? null : shown;
  /** Another video is being made, so this one has to wait its turn. */
  const lineUp = many || (queue.queue.active && hasWork(queue.queue));

  const start = async () => {
    if (videos.length === 0 || !language) return;
    setCreating(true);
    const { kind, originalVoice, adds, burnSubtitles, look } = settings;
    onChoices({ kind, originalVoice, adds, burnSubtitles, look: lookToKeep(look) });
    if (lineUp) {
      const added = await queue.add(videos, language, settings, stopForReview, many && afterFirst, subtitles);
      setCreating(false);
      if (!added) return;
      choose([]);
      forget();
      await dubbing.reload();
      return;
    }
    await dubbing.create(videos[0], language, settings, stopForReview, subtitles, () => {
      choose([]);
      forget();
      setCreating(false);
    });
    setCreating(false);
  };

  const chooseLanguage = (next: DubbingLanguage) => {
    setLanguage(next);
    // The file beside the video may be in the other language.
    if (language && next !== language && subtitles && !subtitles.vietnamese) setSubtitles({ ...subtitles, path: null });
  };
  const change = (part: Partial<DubbingSettings>) => setChosen((previous) => ({ ...previous, ...part }));
  const readAloud = hasVoice(settings.adds);
  const work = workSeconds(video?.look?.seconds ?? 0, settings.adds, settings.burnSubtitles, language ?? "english");
  const lacksModels = language === "chinese" && (!chineseTools.status || chineseTools.needed);
  const lacksFile = !many && subtitles !== null && subtitles.path === null;
  const ready = many || (video !== null && video.look !== null);
  const picker = { active: active && !hidden, disabled: creating, icon: FilmSlateIcon, extensions: VIDEO_EXTENSIONS, fileKind: "Video", onPick: pick, onPickMany: (paths: string[]) => void pickMany(paths) };
  const name = many ? `${videos.length} video` : videos.length === 1 ? baseName(videos[0]) : "";

  if (isHome) {
    // Nothing else is there yet, so there is room to explain.
    const isNew = dubbing.list.length === 0 && queue.queue.items.length === 0;
    return (
      <div className="flex min-h-0 flex-1 flex-col" hidden={hidden}>
        <header className="flex min-h-19 items-center px-7 pt-6 pb-4">
          <h1 ref={title} tabIndex={-1} className="truncate text-2xl outline-none">VietSub và Thuyết Minh</h1>
        </header>
        {notice}
        <div className="animate-scene-enter min-h-0 flex-1 overflow-y-auto px-7 pt-1 pb-7">
          <section aria-label="Video mới" className="mb-8">
            <AudioFilePicker
              {...picker}
              label="Chọn hoặc kéo video tiếng Anh, tiếng Trung vào cửa sổ"
              hint="MP4, MOV, MKV, WebM. Chọn được nhiều tập một lúc, hoặc kéo cả thư mục. Có tệp .srt, .vtt thì thả vào cùng."
              band={isNew ? undefined : "Chọn video"}
              className={isNew ? "min-h-48 flex-col justify-center text-center short:min-h-32" : undefined}
            />
            {videos.length > 0 && (
              <div className="bg-accent/50 mt-3 flex items-center gap-3 rounded-xl px-4 py-2.5">
                <p className="mr-auto min-w-0 truncate">
                  <span className="text-muted-foreground">Đang chuẩn bị:</span> <span className="font-medium">{name}</span>
                </p>
                <Button size="sm" onClick={() => setAway(false)}>
                  Tiếp tục <ArrowRightIcon weight="bold" />
                </Button>
                <Button variant="ghost" size="icon-sm" aria-label={`Bỏ ${name}`}
                  title="Bỏ, không làm nữa"
                  onClick={() => {
                    choose([]);
                    forget();
                  }}
                >
                  <XIcon />
                </Button>
              </div>
            )}
          </section>
          <DubWaiting videos={toReview(queue.queue, queue.progress, dubbing.list)} disabled={creating} onOpen={(id) => void dubbing.open(id)} />
          <DubQueuePanel state={queue} disabled={creating} onOpen={(id) => void dubbing.open(id)} />
          <DubRecent
            list={dubbing.list.filter((item) => !queue.queue.items.some((queued) => queued.id === item.id))}
            disabled={creating}
            onOpen={(id) => void dubbing.open(id)}
            onRemove={(id, withVideos) => void dubbing.remove(id, withVideos)}
            onTrim={(id) => void dubbing.trim(id)}
            onRename={(id, name) => void dubbing.renameListed(id, name)}
          />
        </div>
      </div>
    );
  }

  const part = (id: Section) => ({ open: section === id, onToggle: () => setSection(section === id ? null : id) });
  const hint = !ready
    ? video?.error
      ? "Không dùng được video này. Hãy đổi video khác."
      : "Đang xem video…"
    : !language
      ? "Chọn tiếng gốc của video trước đã."
      : lacksModels
        ? "Tải mô hình tiếng Trung trước đã."
        : lacksFile
          ? "Chọn tệp phụ đề ở mục “Tệp phụ đề có sẵn” trước đã."
          : lineUp
            ? `Máy làm lần lượt từng video.${many && settings.names.length === 0 ? " Ghi tên nhân vật hoặc chọn bộ tên trước thì cả bộ dịch thống nhất hơn." : ""}`
            : stopForReview
              ? `Có bản dịch để duyệt sau ${roughDuration(work.untilReview)}. Duyệt xong mất thêm ${roughDuration(work.all - work.untilReview)}.`
              : `Mất ${roughDuration(work.all)}. Video mới nằm cạnh video gốc.`;

  return (
    <div className="flex min-h-0 flex-1 flex-col" hidden={hidden}>
      <header className="flex min-h-19 items-center gap-2 px-7 pt-6 pb-4">
        <Button variant="ghost" size="icon" aria-label="Về trang đầu" title="Về trang đầu, video vẫn được giữ" disabled={creating} onClick={() => setAway(true)}>
          <ArrowLeftIcon />
        </Button>
        <h1 ref={title} tabIndex={-1} className="truncate text-2xl outline-none" title={name}>
          {name}
        </h1>
        <p className="text-muted-foreground ml-1 shrink-0 text-sm" role="status">
          {video?.error ? "Không dùng được video này" : video && !video.look ? "Đang xem video…" : video?.look && `${roughDuration(video.look.seconds).replace(/^khoảng /, "")}, ${fileSize(video.look.bytes)}`}
        </p>
        <div className="ml-auto shrink-0">
          <FilePickButton {...picker} label={many ? "Thêm video" : "Đổi video"} />
        </div>
      </header>
      {notice}
      <div className="animate-scene-enter min-h-0 flex-1">
        <SplitView
          id="dub"
          label="Tùy chọn cho video"
          narrow="keep"
          size={OPTIONS}
          side={
            <div className="flex min-h-0 flex-1 flex-col">
              <div className="grid min-h-0 flex-1 grid-cols-1 content-start gap-4 overflow-y-auto px-5 pt-1 pb-5">
                <div className={cn("grid gap-3 rounded-xl border p-3 transition-colors duration-200", !language && "border-ring bg-accent/40")}>
                  <SegmentedChoice label={many ? "Tiếng gốc trong các video" : "Tiếng gốc trong video"} options={LANGUAGES} value={language} onChange={chooseLanguage} />
                  {language === "chinese" && <DubChineseTools tools={chineseTools} />}
                </div>
                <ResultCards value={settings.adds} onChange={(adds) => change({ adds })} />
                <div className="rounded-xl border">
                  {hasSubtitles(settings.adds) && (
                    <OptionSection icon={OPTION_GROUPS.subtitles.icon} name="Kiểu phụ đề" summary={describeSubtitles(settings)} {...part("subtitles")}>
                      <SubtitleForm burn={settings.burnSubtitles} onChange={(burnSubtitles) => change({ burnSubtitles })} />
                      {settings.burnSubtitles && <LookChoices look={settings.look} onChange={(look) => change({ look })} />}
                    </OptionSection>
                  )}
                  {readAloud && (
                    <OptionSection icon={OPTION_GROUPS.voice.icon} name="Giọng đọc" summary={describeVoiceChoice(settings, voices.voices)} {...part("voice")}>
                      <DubVoiceOptions settings={settings} voices={voices.voices} onChange={change} />
                    </OptionSection>
                  )}
                  <OptionSection icon={OPTION_GROUPS.translation.icon} name="Bản dịch" summary={describeTranslation(settings)} {...part("translation")}>
                    <DubTranslationOptions language={language} settings={settings} onChange={change} />
                  </OptionSection>
                  <OptionSection icon={FileTextIcon} name="Tệp phụ đề có sẵn" summary={describeSubtitleFile(subtitles, many)} {...part("file")}>
                    {language ? (
                      <DubSubtitleFile video={many ? null : videos[0]} language={language} value={subtitles} onChange={setSubtitles} />
                    ) : (
                      <p className="text-muted-foreground text-sm">Chọn tiếng gốc trước, rồi chọn tệp .srt hoặc .vtt ở đây.</p>
                    )}
                  </OptionSection>
                </div>
              </div>
              <div className="border-t px-5 pt-3.5 pb-4">
                <label className="flex cursor-pointer items-center gap-3">
                  <Checkbox checked={stopForReview} disabled={creating} onCheckedChange={(checked) => onStopForReview(checked === true)} />
                  <span className="font-medium">Dừng để duyệt bản dịch</span>
                </label>
                {many && stopForReview && (
                  <label className="mt-2 flex cursor-pointer gap-3">
                    <Checkbox className="mt-1" checked={afterFirst} disabled={creating} onCheckedChange={(checked) => setAfterFirst(checked === true)} />
                    <span>
                      <span className="font-medium">Chờ duyệt tập đầu rồi mới dịch các tập sau</span>
                      <span className="text-muted-foreground block text-sm">Nên bật khi phim chưa có bộ tên. Tắt thì máy dịch hết, hợp để chạy qua đêm.</span>
                    </span>
                  </label>
                )}
                <p id="dub-start-hint" className="text-muted-foreground mt-2 mb-2.5 text-sm">
                  {hint}
                </p>
                <Button className="h-11 w-full text-base" aria-describedby="dub-start-hint" disabled={!ready || !language || lacksModels || lacksFile || (readAloud && !settings.voice) || creating} onClick={() => void start()}>
                  {creating ? <SpinnerIcon className="size-5 animate-spin" /> : lineUp ? <QueueIcon weight="fill" className="size-5" /> : <FilmSlateIcon weight="fill" className="size-5" />}{" "}
                  {creating && many ? "Đang xem từng video…" : many ? `Thêm ${videos.length} video vào hàng đợi` : lineUp ? "Thêm vào hàng đợi" : readAloud ? "Bắt đầu lồng tiếng" : "Bắt đầu làm vietsub"}
                </Button>
              </div>
            </div>
          }
        >
          <div className="h-full overflow-y-auto pt-1 pr-7 pb-7 pl-7">
            {shown && <DubSample video={shown} settings={settings} onChange={change} height={many ? "45vh" : DUB_PICTURE_HEIGHT} />}
            {shown?.look?.isHdr && hasSubtitles(settings.adds) && settings.burnSubtitles && (
              <p className="bg-accent/50 mt-3 rounded-xl px-4 py-2.5 text-sm">
                Video này là HDR. Khi in phụ đề, màu được đổi về màu thường để xem đúng ở mọi nơi. Muốn giữ HDR thì mở “Kiểu phụ đề” và chọn “Lớp rời”.
              </p>
            )}
            {many && (
              <div className="mt-5">
                <DubVideos videos={videos} shown={shown?.path ?? null} onShow={(path) => (path !== shown?.path || shown.error) && void show(path)} disabled={creating} onChange={choose} />
              </div>
            )}
          </div>
        </SplitView>
      </div>
    </div>
  );
}
