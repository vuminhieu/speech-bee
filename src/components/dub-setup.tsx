import { ArrowLeftIcon, ArrowRightIcon, FileTextIcon, FilmSlateIcon, QueueIcon, SpinnerIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { type ReactNode, useEffect, useRef, useState } from "react";
import { toast } from "sonner";
import { AudioFilePicker, FilePickButton } from "@/components/audio-file-picker";
import { DubLanguageTools } from "@/components/dub-language-tools";
import { DubQueuePanel } from "@/components/dub-queue";
import { DubRecent } from "@/components/dub-recent";
import { ResultCards, SubtitleForm } from "@/components/dub-result";
import { DubSample, type ShownVideo } from "@/components/dub-sample";
import { DubTranslationOptions, DubVoiceOptions, OPTION_GROUPS } from "@/components/dub-settings";
import { DubSubtitleFile } from "@/components/dub-subtitle-file";
import { DubScreenTools, DubVideoSubtitles } from "@/components/dub-video-subtitles";
import { DubFilmName, DubNewVideos } from "@/components/dub-new-videos";
import { DubNameField } from "@/components/dub-name-field";
import { DubWaiting } from "@/components/dub-waiting";
import { LookChoices } from "@/components/dub-look";
import { OptionSection } from "@/components/option-section";
import { SegmentedChoice } from "@/components/segmented-choice";
import { SplitView } from "@/components/split-view";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import type { DubbingState } from "@/hooks/use-dubbing";
import type { DubbingQueueState } from "@/hooks/use-dubbing-queue";
import { type DubbingToolsState, lacksToolsFor, type LanguageTools } from "@/hooks/use-dubbing-tools";
import { useGoHome } from "@/hooks/use-go-home";
import type { Voices } from "@/hooks/use-voices";
import { DUB_PICTURE_HEIGHT } from "@/lib/dub-layout";
import { lookToKeep } from "@/lib/dub-look";
import { isSubtitleFile, skippedText, videosBeside } from "@/lib/dub-drop";
import { hasWork, inOrder, toReview } from "@/lib/dub-queue";
import { videosIn } from "@/lib/dub-queue-api";
import { hasSubtitles, hasVoice, translateFactor, workSeconds } from "@/lib/dub-result";
import { describeSubtitleFile, describeSubtitles, describeTranslation, describeVoiceChoice } from "@/lib/dub-summary";
import { type DubbingLanguage, type DubbingSettings, IN_VIDEO, LANGUAGES, languageName, lookAtVideo, openDubbing, subtitlesAreVietnamese, type SubtitleSource } from "@/lib/dubbing-api";
import type { Film } from "@/lib/film-api";
import { episodesOfFilm } from "@/lib/films";
import { baseName, errorMessage, fileName, fileSize } from "@/lib/format";
import { isFilm, knownFilmFor, type Naming, newVideos, NO_NAMES, sorted, stopReason, withVideos } from "@/lib/new-film";
import type { PaneSize } from "@/lib/pane-width";
import type { DubbingChoices } from "@/lib/settings";
import { roughDuration } from "@/lib/speech-estimate";
import { dubbingVoice } from "@/lib/voice-list";

const OPTIONS: PaneSize = { unit: "rem", usual: 26, min: 22, max: 34 };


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
  films: Film[];
  /** Videos or folders the user chose as more episodes of a film. Another object for each time. */
  request: { film: Film; paths: string[] } | null;
  /** They are here now, with the options of the film. */
  onRequestReady: () => void;
  /** Shows the page of a film. */
  onFilm: (id: string) => void;
  languageTools: LanguageTools;
  screenTools: DubbingToolsState;
  translatesSlowly: boolean;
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
export function DubSetup({ hidden, active, homePresses, notice, dubbing, queue, films, request, onRequestReady, onFilm, languageTools, screenTools, translatesSlowly, voices, usualVoice, usualChoices, onChoices, stopForReview, onStopForReview }: Props) {
  /** Several are made one after the other, all with the same options. */
  const [videos, setVideos] = useState<string[]>([]);
  const [naming, setNaming] = useState<Naming>(NO_NAMES);
  /** Films these videos do not belong to, says the user. */
  const [refused, setRefused] = useState<string[]>([]);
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
  /** Whether the words are taken from the subtitles in the video. Null until it is answered, for each video anew. */
  const [inVideo, setInVideo] = useState<boolean | null>(null);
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

  const { list } = dubbing;

  /** Those that the film does not have yet. */
  const without = (film: string, paths: string[]) => {
    const own = new Set(list.flatMap((item) => (item.film?.id === film ? [item.video.toLowerCase()] : [])));
    return paths.filter((path) => !own.has(path.toLowerCase()));
  };

  const choose = (next: string[]) => {
    setVideos(next);
    if (next.length === 0) {
      setNaming(NO_NAMES);
      setRefused([]);
    }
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
    setInVideo(null);
    setSubtitles(null);
    setAway(false);
    setVideos([path]);
    setNaming(withVideos(NO_NAMES, [path]));
    setRefused([]);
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
    const adds = listed && !away;
    const [subtitleFile] = dropped.filter(isSubtitleFile);
    const paths = dropped.filter((path) => !isSubtitleFile(path));
    try {
      const { videos: usable, skipped } = await videosIn(paths);
      if (skipped.length > 0) toast.warning(skippedText(skipped), { duration: 15_000 });
      const found = inOrder([...(adds ? videos : []), ...(adds && naming.known ? without(naming.known, usable) : usable)]);
      if (paths.length === 0) {
        // Only subtitles.
      } else if (found.length === 0) toast.error("Không thấy video MP4, MOV, MKV hay WebM nào trong những gì bạn chọn.");
      else if (found.length === 1 && !adds) pick(found[0]);
      else {
        if (away) forget();
        if (!adds) {
          setLanguage(null);
          setInVideo(null);
          setSubtitles(null);
          setRefused([]);
        }
        setAway(false);
        const next = withVideos(adds ? naming : NO_NAMES, found);
        setNaming(next);
        choose(sorted(found, next));
      }
      if (subtitleFile) await takeSubtitles(subtitleFile, paths.length === 0 ? [] : found);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };

  const prepareEpisodes = async (film: Film, dropped: string[]) => {
    const [subtitleFile] = dropped.filter(isSubtitleFile);
    try {
      const { videos: usable, skipped } = await videosIn(dropped.filter((path) => !isSubtitleFile(path)));
      if (skipped.length > 0) toast.warning(skippedText(skipped), { duration: 15_000 });
      const left = without(film.id, usable);
      if (left.length === 0) return void toast.info(usable.length === 0 ? "Không thấy video MP4, MOV, MKV hay WebM nào trong những gì bạn chọn." : "Các video này đều đã có trong phim.");
      const next = { ...withVideos(NO_NAMES, left), known: film.id };
      setNaming(next);
      setChosen(film.settings ?? { ...usualChoices, notes: "", names: [], voice: "" });
      setLanguage(film.language);
      setInVideo(null);
      setSubtitles(null);
      setRefused([]);
      setAway(false);
      choose(sorted(left, next));
      onRequestReady();
      if (subtitleFile) await takeSubtitles(subtitleFile, left);
    } catch (e) {
      toast.error(errorMessage(e));
    }
  };
  useEffect(() => {
    if (request) void prepareEpisodes(request.film, request.paths);
    // Only once for each request.
  }, [request]);

  /** Back to where the user came from. What was chosen is kept. */
  const leave = () => {
    setAway(true);
    if (known) onFilm(known.id);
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
  const inFilm = isFilm(videos, naming);
  /** They are shown as a list. */
  const listed = many || inFilm;
  const known = films.find((film) => film.id === naming.known) ?? null;
  const taken = list.flatMap((item) => (known && item.film?.id === known.id ? [item.film.episode] : []));
  const suggested = known || (many && !naming.asFilm) ? null : knownFilmFor(videos, many ? naming.film : "", films.filter((film) => !refused.includes(film.id)), list);
  const video = listed ? null : shown;
  /** Another video is being made, so this one has to wait its turn. */
  const lineUp = listed || (queue.queue.active && hasWork(queue.queue));

  const start = async () => {
    if (videos.length === 0 || !language) return;
    const words = subtitles ?? (inVideo ? IN_VIDEO : null);
    setCreating(true);
    const { kind, originalVoice, adds, burnSubtitles, look } = settings;
    onChoices({ kind, originalVoice, adds, burnSubtitles, look: lookToKeep(look) });
    if (lineUp) {
      const film = known ? { known: known.id } : inFilm ? { new: naming.film.trim() } : null;
      const added = await queue.add(newVideos(videos, naming), film, language, settings, stopForReview, many && afterFirst, words);
      setCreating(false);
      if (added.length === 0) return;
      choose([]);
      forget();
      await dubbing.reload();
      // Its episodes are followed there. Without it they are still in the queue.
      const filmId = film && (known?.id ?? (await openDubbing(added[0]).catch(() => null))?.film?.id);
      if (filmId) onFilm(filmId);
      return;
    }
    await dubbing.create(videos[0], naming.names[videos[0]]?.trim() || null, language, settings, stopForReview, words, () => {
      choose([]);
      forget();
      setCreating(false);
    });
    setCreating(false);
  };

  const chooseLanguage = (next: DubbingLanguage) => {
    setLanguage(next);
    if (next !== language) setInVideo(null);
    // The file beside the video may be in the other language.
    if (language && next !== language && subtitles && !subtitles.vietnamese) setSubtitles({ ...subtitles, path: null });
  };
  const rename = (part: Partial<Naming>) => {
    if (part.known === null && naming.known) setRefused([...refused, naming.known]);
    setNaming((previous) => ({ ...previous, ...part }));
  };
  /** More episodes for a film the user has, with its options. */
  const joinFilm = (film: Film) => {
    const left = without(film.id, videos);
    if (left.length === 0) return void toast.info(videos.length === 1 ? `Video này đã có trong phim “${film.name}”.` : `Các video này đều đã có trong phim “${film.name}”.`);
    if (left.length < videos.length) toast.info(`Đã bỏ ${videos.length - left.length} video có sẵn trong phim.`);
    setNaming((previous) => ({ ...withVideos(previous, left), known: film.id }));
    if (film.settings) setChosen(film.settings);
    setLanguage(film.language);
    choose(left);
  };
  const change = (part: Partial<DubbingSettings>) => setChosen((previous) => ({ ...previous, ...part }));
  const readAloud = hasVoice(settings.adds);
  const work = workSeconds(video?.look?.seconds ?? 0, settings.adds, settings.burnSubtitles, language ?? "english", !subtitles && inVideo === true, translateFactor(translatesSlowly));
  const lacksModels = lacksToolsFor(languageTools, language);
  const unanswered = language !== null && !subtitles && inVideo === null;
  const lacksReader = !subtitles && inVideo === true && !lacksModels && (!screenTools.status || screenTools.needed);
  const blocked = listed ? stopReason(videos, naming, taken) : videos.length === 1 ? stopReason(videos, naming, []) : null;
  const lacksFile = !many && subtitles !== null && subtitles.path === null;
  const ready = listed || (video !== null && video.look !== null);
  const picker = { active: active && !hidden, disabled: creating, icon: FilmSlateIcon, extensions: VIDEO_EXTENSIONS, fileKind: "Video", onPick: pick, onPickMany: (paths: string[]) => void pickMany(paths) };
  const name = listed ? (inFilm && (known?.name ?? naming.film.trim())) || `${videos.length} video` : videos.length === 1 ? naming.names[videos[0]]?.trim() || baseName(videos[0]) : "";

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
              folders
              label="Chọn hoặc kéo video tiếng Anh, tiếng Trung, tiếng Nhật vào cửa sổ"
              hint="MP4, MOV, MKV, WebM. Chọn được nhiều tập một lúc, hoặc cả thư mục phim. Có tệp .srt, .vtt thì thả vào cùng."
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
          <DubQueuePanel state={queue} films={films} list={list} disabled={creating} onOpen={(id) => void dubbing.open(id)} onFilm={onFilm} />
          <DubRecent
            films={films.map((film) => ({ film, rows: episodesOfFilm(film.id, list, queue.queue, queue.progress) }))}
            order={list.map(({ id }) => id)}
            onFilm={onFilm}
            list={dubbing.list.filter((item) => !films.some((film) => film.id === item.film?.id) && !queue.queue.items.some((queued) => queued.id === item.id))}
            disabled={creating}
            onOpen={(id) => void dubbing.open(id)}
            onRemove={(id, withVideos) => void dubbing.remove(id, withVideos)}
            onTrim={(id) => void dubbing.trim(id)}
            onRename={(id, name) => void dubbing.renameListed(id, name)}
            onChanged={() => void dubbing.reload()}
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
      : blocked
        ? blocked
      : lacksModels
        ? `Tải mô hình ${languageName(language)} trước đã.`
        : unanswered
          ? "Cho biết video có sẵn phụ đề không trước đã."
        : lacksReader
          ? "Tải mô hình đọc phụ đề trước đã."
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
        <Button variant="ghost" size="icon" aria-label={known ? "Về trang phim" : "Về trang đầu"} title={known ? "Về trang phim, video vẫn được giữ" : "Về trang đầu, video vẫn được giữ"} disabled={creating} onClick={leave}>
          <ArrowLeftIcon />
        </Button>
        <h1 ref={title} tabIndex={-1} className={listed ? "truncate text-2xl outline-none" : "sr-only"} title={name}>
          {!listed ? `Chuẩn bị ${name}` : known ? "Thêm tập" : inFilm ? "Phim mới" : `${videos.length} video`}
        </h1>
        {!listed && <DubNameField video={videos[0]} value={naming.names[videos[0]] ?? ""} adds={settings.adds} disabled={creating} onChange={(typed) => rename({ names: { [videos[0]]: typed } })} />}
        <p className="text-muted-foreground ml-1 shrink-0 text-sm" role="status">
          {video?.error ? "Không dùng được video này" : video && !video.look ? "Đang xem video…" : video?.look && `${roughDuration(video.look.seconds).replace(/^khoảng /, "")}, ${fileSize(video.look.bytes)}`}
        </p>
        <div className="ml-auto shrink-0">
          <FilePickButton {...picker} label={listed ? "Thêm video" : "Đổi video"} />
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
                <div className={cn("grid gap-3 rounded-xl border p-3 transition-colors duration-200", (!language || unanswered) && "border-ring bg-accent/40")}>
                  <SegmentedChoice label={many ? "Tiếng gốc trong các video" : "Tiếng gốc trong video"} options={LANGUAGES} value={language} onChange={chooseLanguage} />
                  <DubLanguageTools language={language} tools={languageTools} />
                  {language && !subtitles && <DubVideoSubtitles many={many} language={language} value={inVideo} onChange={setInVideo} />}
                  {lacksReader && <DubScreenTools tools={screenTools} />}
                </div>
                <ResultCards value={settings.adds} onChange={(adds) => change({ adds })} />
                <div className="rounded-xl border">
                  {hasSubtitles(settings.adds) && (
                    <OptionSection icon={OPTION_GROUPS.subtitles.icon} name="Kiểu phụ đề" summary={describeSubtitles(settings)} {...part("subtitles")}>
                      <SubtitleForm burn={settings.burnSubtitles} onChange={(burnSubtitles) => change({ burnSubtitles })} />
                      {settings.burnSubtitles && <LookChoices video={shown?.look ? shown.path : null} language={language} screenTools={screenTools} look={settings.look} onChange={(look) => change({ look })} />}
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
                  <OptionSection icon={FileTextIcon} name="Tệp phụ đề có sẵn" summary={describeSubtitleFile(subtitles, many, inVideo === true)} {...part("file")}>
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
                <Button className="h-11 w-full text-base" aria-describedby="dub-start-hint" disabled={!ready || !language || blocked !== null || lacksModels || unanswered || lacksReader || lacksFile || (readAloud && !settings.voice) || creating} onClick={() => void start()}>
                  {creating ? <SpinnerIcon className="size-5 animate-spin" /> : lineUp ? <QueueIcon weight="fill" className="size-5" /> : <FilmSlateIcon weight="fill" className="size-5" />}{" "}
                  {creating && many ? "Đang xem từng video…" : listed ? `Thêm ${videos.length} ${inFilm ? "tập" : "video"} vào hàng đợi` : lineUp ? "Thêm vào hàng đợi" : readAloud ? "Bắt đầu lồng tiếng" : "Bắt đầu làm vietsub"}
                </Button>
              </div>
            </div>
          }
        >
          <div className="h-full overflow-y-auto pt-1 pr-7 pb-7 pl-7">
            {suggested && (
              <div className="bg-accent/60 mb-4 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-xl px-4 py-2.5">
                <p className="mr-auto min-w-0">
                  {many ? "Các video này" : "Video này"} thuộc phim <span className="font-semibold">{suggested.name}</span> bạn đã có?
                </p>
                <Button size="sm" disabled={creating} onClick={() => joinFilm(suggested)}>
                  Thêm vào phim này
                </Button>
                <Button size="sm" variant="ghost" disabled={creating} onClick={() => setRefused([...refused, suggested.id])}>
                  Không phải
                </Button>
              </div>
            )}
            {listed ? (
              <div className="@container mb-5">
                {/* In a narrow window the name comes first, because it has to be filled in. */}
                <div className="grid items-start gap-5 @xl:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
                  <DubFilmName naming={naming} known={known} disabled={creating} onChange={rename} />
                  {shown && (
                    <div className="min-w-0 @xl:order-first">
                      <DubSample video={shown} settings={settings} onChange={change} height="32vh" />
                    </div>
                  )}
                </div>
              </div>
            ) : (
              shown && <DubSample video={shown} settings={settings} onChange={change} height={DUB_PICTURE_HEIGHT} />
            )}
            {shown?.look?.isHdr && hasSubtitles(settings.adds) && settings.burnSubtitles && (
              <p className="bg-accent/50 mt-3 rounded-xl px-4 py-2.5 text-sm">
                Video này là HDR. Khi in phụ đề, màu được đổi về màu thường để xem đúng ở mọi nơi. Muốn giữ HDR thì mở “Kiểu phụ đề” và chọn “Lớp rời”.
              </p>
            )}
            {listed && (
              <div className="mt-5">
                <DubNewVideos
                  videos={videos}
                  naming={naming}
                  known={known}
                  taken={taken}
                  adds={settings.adds}
                  shown={shown?.path ?? null}
                  disabled={creating}
                  onShow={(path) => (path !== shown?.path || shown.error) && void show(path)}
                  onRemove={(path) => choose(videos.filter((other) => other !== path))}
                  onRemoveAll={() => choose([])}
                  onChange={rename}
                  onSort={() => setVideos(sorted(videos, naming))}
                />
              </div>
            )}
          </div>
        </SplitView>
      </div>
    </div>
  );
}
