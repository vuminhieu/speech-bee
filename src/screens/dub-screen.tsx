import { ArrowLeftIcon, PencilSimpleIcon, PlayIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useEffect, useRef, useState } from "react";
import { AudioFilePicker } from "@/components/audio-file-picker";
import { DubLanguageTools } from "@/components/dub-language-tools";
import { DubScreenTools } from "@/components/dub-video-subtitles";
import { DubDone } from "@/components/dub-done";
import { DubFilm } from "@/components/dub-film";
import { DubEditor } from "@/components/dub-editor";
import { DubPicture } from "@/components/dub-picture";
import { DubLanguageSwitch } from "@/components/dub-language-switch";
import { DubShareNames } from "@/components/dub-share-names";
import { DubProgress } from "@/components/dub-progress";
import { DubTools } from "@/components/dub-tools";
import { DubSetup, VIDEO_EXTENSIONS } from "@/components/dub-setup";
import { DubRename } from "@/components/dub-rename";
import { TaskError } from "@/components/task-error";
import { Button } from "@/components/ui/button";
import { useDubbing } from "@/hooks/use-dubbing";
import { useDubbingQueue } from "@/hooks/use-dubbing-queue";
import { useFilms } from "@/hooks/use-films";
import { useQueueApproval } from "@/hooks/use-queue-approval";
import { useGoHome } from "@/hooks/use-go-home";
import { useReadAhead } from "@/hooks/use-read-ahead";
import { type LanguageTools, toolsFor, useDubbingTools } from "@/hooks/use-dubbing-tools";
import type { Voices } from "@/hooks/use-voices";
import type { Film } from "@/lib/film-api";
import { DUB_COLUMNS } from "@/lib/dub-layout";
import { queueShare } from "@/lib/dub-queue";
import { percent } from "@/lib/format";
import type { LastStart } from "@/lib/dub-start";
import type { DubbingChoices } from "@/lib/settings";

interface Props {
  active: boolean;
  /** See `useGoHome`. */
  homePresses: number;
  voices: Voices;
  /** Id of the voice the user chose for new dubbings. */
  usualVoice: string | null;
  /** What the last new dubbing was started with. */
  usualChoices: DubbingChoices;
  onChoices: (choices: DubbingChoices) => void;
  /** Source language and words source of the last dubbing that started, or null. */
  lastStart: LastStart | null;
  onStart: (start: LastStart) => void;
  /** How far the running work is, 0 to 100, or null when nothing runs. */
  onPercent: (percent: number | null) => void;
  /** Id of the dubbing the running work is for, or null when nothing runs. */
  onRunning: (id: string | null) => void;
  /** The same while the tools and models are being installed. */
  onInstallPercent: (percent: number | null) => void;
  /** Whether the open dubbing waits for the user to approve its translation. */
  onWaiting: (waiting: boolean) => void;
  /** Another number whenever another screen may have deleted dubbings or changed how words are read. */
  changes: number;
}

export function DubScreen({ active, homePresses, voices, usualVoice, usualChoices, onChoices, lastStart, onStart, onPercent, onRunning, onInstallPercent, onWaiting, changes }: Props) {
  const dubbing = useDubbing();
  const videoQueue = useDubbingQueue(() => void dubbing.reload());
  const { queue, progress: queueProgress } = videoQueue;
  const films = useFilms(dubbing.list, dubbing.reload);
  /** Id of the film whose page is shown, also behind an open episode. */
  const [filmId, setFilmId] = useState<string | null>(null);
  const film = films.films.find((film) => film.id === filmId) ?? null;
  const [request, setRequest] = useState<{ film: Film; paths: string[] } | null>(null);
  const approval = useQueueApproval(dubbing, queue, setFilmId);
  const tools = useDubbingTools("english");
  const chineseTools = useDubbingTools("chinese");
  const japaneseTools = useDubbingTools("japanese");
  const languageTools: LanguageTools = { chinese: chineseTools, japanese: japaneseTools };
  const screenTools = useDubbingTools("screenText");
  const translatesSlowly = tools.status?.translatesSlowly ?? false;
  // The Chinese ones include those that read the picture.
  useEffect(() => void chineseTools.reload(), [screenTools.needed]);
  useEffect(() => void screenTools.reload(), [chineseTools.needed]);
  /** Where the editor puts its buttons, next to the title. */
  const [actions, setActions] = useState<HTMLElement | null>(null);
  /** The line the user wants to see after looking at the finished video. */
  const [goTo, setGoTo] = useState<{ line: number } | null>(null);
  const [renaming, setRenaming] = useState(false);
  /** Kept here because the form is gone while a dubbing is open. Not saved: forgetting it switched off would skip a review. */
  const [stopForReview, setStopForReview] = useState(true);
  const { current, running, finished, error } = dubbing;
  const inQueue = queueShare(queue, queueProgress);
  const done = running ? percent(running.progress?.share ?? 0) : inQueue === null ? null : percent(inQueue);
  useEffect(() => onPercent(done), [onPercent, done]);
  const runningId = running?.id ?? queue.current;
  useEffect(() => onRunning(runningId), [onRunning, runningId]);
  const installing = tools.progress ?? chineseTools.progress ?? japaneseTools.progress ?? screenTools.progress;
  const installed = installing ? percent(installing.doneBytes / installing.totalBytes) : null;
  useEffect(() => onInstallPercent(installed), [onInstallPercent, installed]);
  const waiting = (running === null && current !== null && current.waitsForReview) || queue.items.some((item) => item.waitsForReview && item.leftOut === null);
  useEffect(() => onWaiting(waiting), [onWaiting, waiting]);
  const { refresh } = dubbing;
  useEffect(() => {
    if (changes > 0) void refresh();
  }, [changes, refresh]);
  // Work that is running stays in view, like without the arrow in the title.
  useGoHome(homePresses, () => {
    setFilmId(null);
    if (current && !running) void dubbing.close();
  });
  const resting = running === null && !finished;
  const title = useRef<HTMLHeadingElement>(null);
  const openId = current?.id ?? null;
  const lastOpen = useRef(openId);
  useEffect(() => {
    // After an approval the next episode takes the place of the last one, which nobody would hear about otherwise.
    if (lastOpen.current !== null && openId !== null && lastOpen.current !== openId) title.current?.focus();
    lastOpen.current = openId;
  }, [openId]);
  /** The queue only gives way when it is reading ahead too. */
  const queueWorks = queue.current !== null && queueProgress?.step !== null;
  const ownAhead = useReadAhead(current, resting && !queueWorks);
  const queueAhead = current && queueProgress?.id === current.id && queueProgress.step === null ? { done: Math.round(queueProgress.share * current.lines.length), total: current.lines.length } : null;
  const ahead = ownAhead ?? queueAhead;
  /** The queue makes the rest of it after the approval. */
  const isQueued = current !== null && queue.items.some((item) => item.id === current.id && !item.exported && item.leftOut === null);
  // Before the translation is finished there is nothing to correct yet.
  const unfinished = current !== null && (current.nextStep === "listen" || current.nextStep === "translate");

  // They may have been removed since it was started.
  const lacksReader = current?.wordsFrom === "video" && current.nextStep === "listen" && screenTools.needed;
  const lacksModels = current?.nextStep === "listen" && (toolsFor(languageTools, current.language)?.needed ?? false);

  // Also while that is not known yet: an older ffmpeg may still be there.
  if (tools.needed || (!tools.status && !tools.error)) return <DubTools tools={tools} />;

  const preparing = current === null && running === null;
  const notice = error && !running && (
    <div className="px-7 pb-4">
      <TaskError message={error} />
    </div>
  );

  return (
    <div className="flex h-full flex-col">
      <DubSetup
        hidden={!preparing || film !== null}
        active={active}
        homePresses={homePresses}
        notice={notice}
        dubbing={dubbing}
        queue={videoQueue}
        films={films.films}
        request={request}
        onRequestReady={() => setFilmId(null)}
        onFilm={setFilmId}
        languageTools={languageTools}
        screenTools={screenTools}
        translatesSlowly={translatesSlowly}
        voices={voices}
        usualVoice={usualVoice}
        usualChoices={usualChoices}
        onChoices={onChoices}
        lastStart={lastStart}
        onStart={onStart}
        stopForReview={stopForReview}
        onStopForReview={setStopForReview}
      />
      {film && (
        <DubFilm
          key={film.id}
          film={film}
          hidden={!preparing}
          active={active}
          notice={notice}
          films={films}
          dubbing={dubbing}
          queue={videoQueue}
          voices={voices.voices}
          screenTools={screenTools}
          usualSettings={{ ...usualChoices, notes: "", names: [], voice: usualVoice ?? "" }}
          onAdd={(paths) => setRequest({ film, paths })}
          onLeave={() => setFilmId(null)}
        />
      )}
      <header hidden={preparing} className="flex min-h-19 items-center gap-2 px-7 pt-6 pb-4">
        {current && !running && (
          <Button variant="ghost" size="icon" aria-label={film ? "Về trang phim" : "Về danh sách video"} title={film ? "Về trang phim" : "Về danh sách video"} onClick={() => void dubbing.close()}>
            <ArrowLeftIcon />
          </Button>
        )}
        <h1 ref={title} tabIndex={-1} className="truncate text-2xl outline-none">
          {current?.title}
        </h1>
        {current && resting && (
          <Button variant="ghost" size="icon" aria-label={current.film ? "Đổi số tập" : "Đổi tên bản lồng tiếng"} title={current.film ? "Đổi số tập" : "Đổi tên"} onClick={() => setRenaming(true)}>
            <PencilSimpleIcon />
          </Button>
        )}
        {current && resting && renaming && (
          <DubRename dubbing={current} onClose={() => setRenaming(false)} onRename={(name) => void dubbing.rename(current.id, name)} onChanged={() => void dubbing.refresh()} />
        )}
        <div ref={setActions} hidden={!resting} className="ml-auto flex shrink-0 gap-2" />
      </header>

      {!preparing && notice}
      {running && <DubProgress running={running} picture={current?.picture ?? null} waitsForQueue={queue.current !== null && queue.current !== running.id} onCancel={dubbing.cancel} />}
      {!running && finished && current && <DubDone project={current} voices={voices.voices} onAccept={() => void dubbing.acceptVideo(current.id)} onEdit={(line) => {
        if (line !== undefined) setGoTo({ line });
        dubbing.edit();
      }} onExport={(choice) => void dubbing.exportVideo(current.id, choice)} onDismissPending={() => void dubbing.dismissPendingExport(current.id)} />}
      {resting && current && !current.videoFound && (
        <div className="grid gap-2 px-7 pb-4">
          <p className="selectable text-destructive">Không tìm thấy video gốc tại {current.video}. Hãy chỉ lại nơi đang để nó.</p>
          <AudioFilePicker
            active={active}
            label="Chọn lại video gốc"
            hint="Lời đã sửa vẫn được giữ"
            extensions={VIDEO_EXTENSIONS}
            fileKind="Video"
            onPick={(path) => void dubbing.moveVideo(current.id, path)}
          />
        </div>
      )}
      {!running && current && unfinished && current.videoFound && (
        <div className={cn("animate-scene-enter min-h-0 flex-1 content-start overflow-y-auto", DUB_COLUMNS)}>
          <DubPicture path={current.picture} />
          <div className="grid content-start gap-5">
            <div>
              <p className="mb-1 text-lg font-semibold">{current.nextStep === "listen" ? "Video này chưa được chép lời" : "Bản dịch chưa xong"}</p>
              <p className="text-muted-foreground">Phần đã làm vẫn được giữ.</p>
            </div>
            {lacksModels && <DubLanguageTools language={current.language} tools={languageTools} />}
            {lacksReader && !lacksModels && <DubScreenTools tools={screenTools} />}
            <Button className="h-11 text-base" disabled={lacksModels || lacksReader} onClick={() => void dubbing.goOn(current.id)}>
              <PlayIcon weight="fill" /> Làm tiếp
            </Button>
            {/* A wrong choice is mostly noticed when nothing was understood. */}
            <div className="border-t pt-4">
              <DubLanguageSwitch project={current} languageTools={languageTools} onListen={(language) => void dubbing.redo(current.id, current, { from: "words", language, subtitles: null }, true)} />
            </div>
          </div>
        </div>
      )}
      {current && !unfinished && (
        // Stays there while it works, so that the place in the table and all choices are kept.
        <div className="animate-scene-enter min-h-0 flex-1" hidden={!resting}>
          <DubEditor key={current.id} actions={actions} project={current} dubbing={dubbing} languageTools={languageTools} screenTools={screenTools} translatesSlowly={translatesSlowly} voices={voices.voices} ahead={ahead} stopForReview={stopForReview} goTo={goTo} onApprove={isQueued ? () => void approval.approve({ id: current.id, title: current.title, film: current.film?.id ?? null }) : undefined} />
          <DubShareNames count={approval.asked} onAnswer={approval.answer} onClose={approval.close} />
        </div>
      )}
    </div>
  );
}
