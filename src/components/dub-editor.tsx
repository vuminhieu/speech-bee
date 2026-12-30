import { CheckCircleIcon, ExportIcon, FilmSlateIcon, FolderOpenIcon, ListChecksIcon, MagnifyingGlassIcon, PlayIcon, SlidersHorizontalIcon, TranslateIcon, WaveformIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { toast } from "sonner";
import { DubCheck } from "@/components/dub-check";
import { DubExport } from "@/components/dub-export";
import { DubLineFocus } from "@/components/dub-line-focus";
import { DubLineTools } from "@/components/dub-line-tools";
import { DubLineRow } from "@/components/dub-line-row";
import { DubOptions } from "@/components/dub-options";
import { DubPendingExportBanner } from "@/components/dub-pending-export-banner";
import { DubPickBar } from "@/components/dub-pick-bar";
import { DubPlayer, type PlayerHandle } from "@/components/dub-player";
import { DubRemovedLines } from "@/components/dub-removed-lines";
import { DubReplace } from "@/components/dub-replace";
import { FilterChips } from "@/components/filter-chips";
import { SplitView } from "@/components/split-view";
import { Button } from "@/components/ui/button";
import type { DubbingState } from "@/hooks/use-dubbing";
import type { DubbingToolsState, LanguageTools } from "@/hooks/use-dubbing-tools";
import { useClipPreview } from "@/hooks/use-clip-preview";
import { useLineRemoval } from "@/hooks/use-line-removal";
import { useTextReplace } from "@/hooks/use-text-replace";
import type { Voice } from "@/lib/api";
import { problemsOf } from "@/lib/dub-check";
import { isSame } from "@/lib/dub-redo";
import { hasVoice } from "@/lib/dub-result";
import { isTextFieldTarget, keysOf, movedTo, placesOf, rangeShown } from "@/lib/dub-line-edit";
import { chosenAfterTime, type LineFilter, lineAtTime, linesFor, mayBeTooLong, needsTranslation, passes } from "@/lib/dub-lines";
import { aheadText, hasUnexported, hasVideo, soundNotice } from "@/lib/dub-state";
import { type Dubbing, type DubLine, type LineChange, previewDubbingLine, type ReadAhead, showDubbedVideo, languageName, type VideoAdds } from "@/lib/dubbing-api";
import { errorMessage, fileName, fileSize } from "@/lib/format";
import type { PaneSize } from "@/lib/pane-width";

/** The video and the lines both need much room, so they share it. */
const LINES: PaneSize = { unit: "%", usual: 48, min: 35, max: 60 };

const FILTERS: { id: LineFilter; name: string }[] = [
  { id: "all", name: "Tất cả" },
  { id: "problems", name: "Cần xem" },
  { id: "shortened", name: "Đã rút gọn" },
];
/** Before anything is read, nothing is shortened yet. */
const REVIEW_FILTERS: typeof FILTERS = [...FILTERS.slice(0, 2), { id: "long", name: "Có thể quá dài" }];
/** Nothing has to fit a voice. */
const SUBTITLE_FILTERS = FILTERS.slice(0, 2);
const REMOVED_FILTER: (typeof FILTERS)[number] = { id: "removed", name: "Đã xóa" };

interface Props {
  /** Holds the buttons for the whole video. */
  actions: HTMLElement | null;
  project: Dubbing;
  dubbing: DubbingState;
  languageTools: LanguageTools;
  screenTools: DubbingToolsState;
  translatesSlowly: boolean;
  voices: Voice[];
  /** How far the translation was read before the approval. */
  ahead: ReadAhead | null;
  /** What the user chose for new videos. */
  stopForReview: boolean;
  /** For a video of the queue, which makes the rest by itself. */
  onApprove?: () => void;
  /** A line to show, chosen elsewhere. Another object each time. */
  goTo: { line: number } | null;
}

export function DubEditor({ actions, project, dubbing, languageTools, screenTools, translatesSlowly, voices, ahead, stopForReview, onApprove, goTo }: Props) {
  const { id, language, voice, adds, waitsForReview: reviewing } = project;
  const readAloud = hasVoice(adds);
  const videoSeconds = project.source?.seconds ?? Number.POSITIVE_INFINITY;
  const lines = useMemo(() => linesFor(adds, project.lines, videoSeconds), [adds, project.lines, videoSeconds]);
  const player = useRef<PlayerHandle>(null);
  const [playable, setPlayable] = useState(true);
  const [now, setNow] = useState(-1);
  /** The line shown large below the picture: the one last clicked, else the one that is played. */
  const [chosen, setChosen] = useState({ index: 0, typing: false });
  const [chosenFilter, setFilter] = useState<LineFilter>("all");
  /** The line that had the cursor last. It stays when a change takes it out of the filter, because the user may still type in it. */
  const [held, setHeld] = useState<string | null>(null);
  const [open, setOpen] = useState<"settings" | "export" | null>(null);
  const openRef = useRef(open);
  openRef.current = open;
  /** Typed text is only saved when the cursor leaves it. The button must be there before, or clicking it would miss. */
  const [typed, setTyped] = useState(false);
  const [replacing, setReplacing] = useState(false);
  /** The line whose rarely needed tools are open. */
  const [tools, setTools] = useState<number | null>(null);
  /** Lines that are deleted together, or get another voice or form of address. Null while none are being chosen. */
  const [picked, setPicked] = useState<ReadonlySet<number> | null>(null);
  /** Where a choice with Shift begins. */
  const lastPicked = useRef<number | null>(null);
  /** Each time the options or export dialog starts fresh from what is saved. */
  const [opened, setOpened] = useState(0);
  const [exportOpened, setExportOpened] = useState(0);
  /** Optional starting video type when resuming an interrupted export. */
  const [exportInitial, setExportInitial] = useState<{ adds: VideoAdds; burnSubtitles: boolean } | null>(null);
  const { preview, toggle } = useClipPreview();
  const hasRemoved = project.removed.length > 0;
  const filters = useMemo(() => {
    const usual = !readAloud ? SUBTITLE_FILTERS : reviewing ? REVIEW_FILTERS : FILTERS;
    return hasRemoved ? [...usual, REMOVED_FILTER] : usual;
  }, [readAloud, reviewing, hasRemoved]);
  const filter = filters.some(({ id }) => id === chosenFilter) ? chosenFilter : "all";
  const tooLong = useMemo(() => lines.map((line, index) => reviewing && readAloud && mayBeTooLong(line, lines[index + 1])), [lines, reviewing, readAloud]);
  const counts = useMemo(
    () => ({ ...Object.fromEntries(filters.map(({ id }) => [id, lines.filter((line, index) => passes(line, id, tooLong[index])).length])), removed: project.removed.length }) as Record<LineFilter, number>,
    [filters, lines, tooLong, project.removed],
  );
  /** Indices passing the active filter (without `held`), so search results know which lines are filtered out. */
  const filteredSet = useMemo(() => new Set(lines.flatMap((line, index) => (passes(line, filter, tooLong[index]) ? [index] : []))), [lines, filter, tooLong]);
  /** The numbers of the lines in the list. */
  const shown = useMemo(() => lines.flatMap((_, index) => (filteredSet.has(index) || held === `dub-line-${index}` ? [index] : [])), [lines, filteredSet, held]);
  /** For `pick`, which stays the same so that not every row is drawn again. */
  const newestShown = useRef(shown);
  useEffect(() => void (newestShown.current = shown), [shown]);
  // Otherwise the list would go there by itself when a line is deleted later.
  useEffect(() => {
    if (!hasRemoved) setFilter((now) => (now === "removed" ? "all" : now));
  }, [hasRemoved]);
  const untranslated = useMemo(() => lines.filter(needsTranslation).length, [lines]);
  const { changeLines } = dubbing;

  const seek = useCallback((seconds: number) => player.current?.play(seconds), []);
  /** `changes` have the numbers that are on the screen. Others may have been deleted before it is their turn. */
  const changeShown = useCallback(
    (changes: LineChange[]) =>
      changeLines(id, (newest) => {
        const places = placesOf(lines, newest);
        const found = changes.flatMap((change) => {
          const index = places[change.index];
          return index === undefined ? [] : [{ ...change, index }];
        });
        // It was deleted, moved or cut a moment ago. That is no reason to refuse the next work, as a change that got lost is.
        if (found.length < changes.length) toast.error("Câu này vừa thay đổi. Hãy xem lại.");
        return found;
      }),
    [changeLines, id, lines],
  );
  const change = useCallback((lineChange: LineChange) => changeShown([lineChange]), [changeShown]);
  const swapIn = useCallback((make: Parameters<DubbingState["swapTexts"]>[1]) => dubbing.swapTexts(id, make), [dubbing.swapTexts, id]);
  const listen = useCallback((index: number, text: string, line: DubLine) => void toggle(index, () => previewDubbingLine(text, line.voice ?? voice, line.emotion)), [toggle, voice]);
  const pick = useCallback((index: number, range: boolean) => {
    const from = lastPicked.current;
    lastPicked.current = index;
    // What a filter hides is not chosen: nobody would notice that it is deleted too.
    const between = range && from !== null ? rangeShown(newestShown.current, from, index) : null;
    setPicked((before) => {
      const next = new Set(before);
      // With Shift everything in between is chosen, like in lists of files.
      if (between) for (const each of between) next.add(each);
      else if (!next.delete(index)) next.add(index);
      return next;
    });
  }, []);
  const keys = useMemo(() => keysOf(lines), [lines]);
  /** The place of a line that was just deleted. Another object each time. */
  const [gone, setGone] = useState<{ index: number } | null>(null);
  /** The numbers of the lines are others now. */
  const renumber = useCallback((before: DubLine[], now: DubLine[]) => {
    setPicked((picked) => (picked ? new Set() : null));
    setHeld(null);
    setTools(null);
    lastPicked.current = null;
    setChosen(({ index }) => ({ index: movedTo(index, before, now), typing: false }));
    const index = placesOf(before, now).indexOf(undefined);
    setGone(index < 0 ? null : { index });
  }, []);
  const { remove, restore } = useLineRemoval(id, dubbing, renumber);
  const textReplace = useTextReplace(id, dubbing);
  const removeOne = useCallback((index: number) => void remove(lines, [index]), [remove, lines]);
  const showTime = useCallback((seconds: number) => setNow(lineAtTime(lines, seconds)), [lines]);
  const fail = useCallback(() => setPlayable(false), []);

  // Whatever was typed before is in a video that was just written.
  useEffect(() => setTyped(false), [project.exported, project.output]);

  // It may be another file, or back in its place.
  useEffect(() => setPlayable(true), [project.video, project.videoFound]);

  const newestLines = useRef(lines);
  useEffect(() => void (newestLines.current = lines), [lines]);

  const list = useRef<HTMLOListElement>(null);
  useEffect(() => {
    // Not while the user types, and keep a chosen line that shares the same `start` time.
    // Depends only on `now` so saving edits to `lines` never pulls focus back to the playhead line.
    if (now >= 0 && !(document.activeElement instanceof HTMLTextAreaElement)) {
      setChosen((prev) => {
        const next = chosenAfterTime(newestLines.current, prev.index, now);
        return next === prev.index ? prev : { index: next, typing: false };
      });
    }
  }, [now]);
  /** Jumps to a line from search results without changing the active filter or starting playback. */
  const showLine = useCallback(
    (index: number) => {
      const line = lines[index];
      if (!line) return;
      setHeld(`dub-line-${index}`);
      setChosen({ index, typing: false });
      player.current?.seek(line.start);
      requestAnimationFrame(() => {
        document.getElementById(`dub-line-${index}`)?.scrollIntoView({ block: "nearest" });
      });
    },
    [lines],
  );
  const goToLine = useCallback(
    (index: number) => {
      const line = lines[index];
      if (!line) return;
      // A filter could hide it.
      setFilter("all");
      setChosen({ index, typing: false });
      player.current?.play(Math.min(line.start, line.placed?.at ?? line.start));
    },
    [lines],
  );
  const lastGoTo = useRef(goTo);
  useEffect(() => {
    if (goTo && goTo !== lastGoTo.current) goToLine(goTo.line);
    lastGoTo.current = goTo;
  }, [goTo, goToLine]);
  useEffect(() => {
    // Its button is gone, and whoever uses the keyboard goes on at the next line. Only right then: later it would take the cursor away.
    if (!gone || document.activeElement !== document.body) return;
    const next = newestShown.current.find((index) => index >= gone.index) ?? newestShown.current.at(-1);
    list.current?.querySelector<HTMLElement>(`#dub-line-${next} [data-remove]`)?.focus({ preventScroll: true });
  }, [gone]);
  // Lines can be joined.
  const focused = Math.min(chosen.index, lines.length - 1);
  useEffect(() => {
    // What the user works on in the list must not be scrolled out of sight by playback.
    if (list.current?.contains(document.activeElement)) return;
    const row = document.getElementById(`dub-line-${focused}`);
    if (row && list.current && document.activeElement?.closest("[data-dub-replace]")) {
      // Only the list follows: scrolling the whole column would push the field that is being typed in out of sight.
      const box = list.current.getBoundingClientRect();
      const { top, bottom } = row.getBoundingClientRect();
      if (top < box.top) list.current.scrollTop -= box.top - top;
      else if (bottom > box.bottom) list.current.scrollTop += Math.min(bottom - box.bottom, top - box.top);
      return;
    }
    row?.scrollIntoView({ block: "nearest" });
  }, [focused]);
  const following = lines.findIndex((line, index) => index > focused && passes(line, filter, tooLong[index]));
  const chooseRow = (target: EventTarget) => {
    const row = target instanceof Element ? target.closest("li")?.id.match(/^dub-line-(\d+)$/) : null;
    if (row) setChosen({ index: Number(row[1]), typing: false });
  };

  const openSettings = () => {
    setOpened((times) => times + 1);
    setOpen("settings");
  };
  const openExport = (initial: { adds: VideoAdds; burnSubtitles: boolean } | null = null) => {
    void dubbing.settled().then(() => {
      // Do not replace another dialog (e.g. DubOptions) the user opened while pending edits were saving.
      if (openRef.current !== null) return;
      setExportInitial(initial);
      setExportOpened((times) => times + 1);
      setOpen("export");
    });
  };

  const show = () => showDubbedVideo(id).catch((e) => toast.error(errorMessage(e)));
  const isThere = project.output !== null && project.outputBytes !== null;
  const isSaved = isThere && project.exported;
  /** Something was found, which has to be seen without scrolling. */
  const isOdd = isSaved && (problemsOf(project)?.length ?? 0) > 0;
  const check = <DubCheck project={project} onLine={goToLine} onAccept={() => void dubbing.acceptVideo(id)} className="my-3" />;
  const notice = soundNotice(project);
  const hasOldVideo = hasVideo(project);
  const unexported = hasUnexported(project, typed);
  const isGone = (id: string) => !voices.some((known) => known.id === id);
  const noVoice = readAloud && (isGone(voice) || lines.some((line) => line.voice !== null && !line.skip && isGone(line.voice)));

  return (
    <>
      {actions &&
        createPortal(
          <>
            <Button variant="outline" size="lg" onClick={openSettings}>
              <SlidersHorizontalIcon /> Tùy chọn
            </Button>
            {reviewing && untranslated > 0 && (
              <Button size="lg" className="px-4" disabled={!project.videoFound} onClick={() => void dubbing.translateMissing(id)}>
                <TranslateIcon weight="fill" /> Dịch lại {untranslated.toLocaleString("vi-VN")} câu
              </Button>
            )}
            {reviewing ? (
              <Button
                size="lg"
                variant={untranslated > 0 ? "outline" : "default"}
                className="px-4"
                disabled={!project.videoFound || untranslated > 0 || noVoice}
                onClick={() => (onApprove ? onApprove() : void dubbing.approve(id))}
              >
                <CheckCircleIcon weight="fill" /> {onApprove ? "Duyệt" : !project.output ? "Duyệt và tạo video" : readAloud ? "Duyệt và đọc" : "Duyệt bản dịch"}
              </Button>
            ) : (
              <Button
                size="lg"
                variant={unexported || !hasOldVideo ? "default" : "outline"}
                className="px-4"
                disabled={!project.videoFound}
                title={unexported ? "Có thay đổi chưa xuất" : undefined}
                onClick={() => openExport(null)}
              >
                <ExportIcon weight="fill" /> Xuất video
                {unexported && (
                  <>
                    <span className="bg-honey size-2 shrink-0 rounded-full" aria-hidden />
                    <span className="sr-only">, có thay đổi chưa xuất</span>
                  </>
                )}
              </Button>
            )}
          </>,
          actions,
        )}
      <div className="flex h-full flex-col">
        {reviewing && (
          <div className="bg-warning-soft mx-7 mb-4 short:mb-2 rounded-xl px-4 py-2.5 short:py-1.5 text-sm short:text-xs">
            <p role="status">
              <span className="font-medium">{untranslated > 0 ? `${untranslated.toLocaleString("vi-VN")} câu chờ dịch lại.` : "Bản dịch chờ bạn duyệt."}</span>{" "}
              {untranslated > 0
                ? "Sửa hết các câu gốc cần sửa rồi dịch lại một lượt, hoặc tự viết câu tiếng Việt."
                : `Bấm ô chữ để sửa, Enter sang câu sau, chữ được lưu ngay. ${
                    noVoice
                      ? "Có giọng đọc không còn nữa. Hãy chọn giọng khác trong “Tùy chọn”, hoặc ở câu có ghi tên giọng, rồi mới duyệt."
                      : readAloud
                        ? "Duyệt xong giọng Việt mới được ghép vào video."
                        : project.output
                          ? "Duyệt xong hãy bấm “Xuất video”."
                          : "Duyệt xong phụ đề mới được ghi vào video."
                  }`}
            </p>
            {project.wordsFrom === "notInVideo" && <p>Không tìm thấy phụ đề {languageName(language)} trong video, nên máy đã nghe lời nói.</p>}
            {/* Not a status: it would be read out with every line. */}
            {ahead && <p className="text-muted-foreground tabular-nums">{aheadText(ahead)}</p>}
          </div>
        )}
        {project.pendingExport?.recovered && !reviewing && (
          <DubPendingExportBanner
            disabled={!project.videoFound}
            className="mx-7 mb-4 short:mb-2"
            onResume={() =>
              openExport({
                adds: project.pendingExport!.adds,
                burnSubtitles: project.pendingExport!.burnSubtitles,
              })
            }
            onDismiss={() => void dubbing.dismissPendingExport(id)}
          />
        )}
        {notice && (
          <div className="bg-accent/50 mx-7 mb-4 short:mb-2 flex items-center gap-3 rounded-xl py-2 short:py-1.5 pr-2 pl-4 text-sm short:text-xs">
            <p className="mr-auto">{notice.text}</p>
            <Button variant="outline" disabled={!project.videoFound} onClick={() => void dubbing[notice.action](id)}>
              {notice.action === "run" ? <PlayIcon /> : <WaveformIcon />} {notice.button}
            </Button>
          </div>
        )}
        <div className="min-h-0 flex-1">
          <SplitView
            id="dub-lines"
            label="Lời từng câu"
            narrow="keep"
            size={LINES}
            side={
                <div className={cn("@container/lines flex min-h-0 flex-1 flex-col pr-4 pl-4", replacing && filter !== "removed" && "overflow-y-auto")}>
                  <div className="flex shrink-0 items-center gap-2 pb-2.5 short:pb-1.5">
                    <FilterChips
                      filters={filters}
                      counts={counts}
                      value={filter}
                      onChange={(id) => {
                        setFilter(id);
                        setHeld(null);
                      }}
                    />
                    <div hidden={filter === "removed"} className="ml-auto flex shrink-0">
                      <Button
                        variant="ghost"
                        size="sm"
                        className={cn(picked && "bg-accent text-accent-foreground")}
                        title={readAloud ? "Chọn nhiều câu để xóa, đổi giọng hoặc xưng hô" : "Chọn nhiều câu để xóa hoặc đổi xưng hô"}
                        aria-label="Chọn câu"
                        aria-expanded={picked !== null}
                        onClick={() => {
                          lastPicked.current = null;
                          setPicked(picked ? null : new Set());
                        }}
                      >
                        <ListChecksIcon /> <span className="hidden @min-[38rem]/lines:inline">Chọn câu</span>
                      </Button>
                      <Button variant="ghost" size="sm" className={cn(replacing && "bg-accent text-accent-foreground")} title="Tìm và thay" aria-label="Tìm và thay" aria-expanded={replacing} onClick={() => setReplacing(!replacing)}>
                        <MagnifyingGlassIcon /> <span className="hidden @min-[38rem]/lines:inline">Tìm và thay</span>
                      </Button>
                    </div>
                  </div>
                  {replacing && filter !== "removed" && (
                    <DubReplace
                      lines={project.lines}
                      visibleIndices={filteredSet}
                      readAloud={readAloud}
                      replace={textReplace}
                      onJump={showLine}
                      onClose={() => setReplacing(false)}
                    />
                  )}
                  {picked && filter !== "removed" && (
                    <DubPickBar
                      lines={project.lines}
                      picked={picked}
                      hidden={[...picked].filter((index) => !shown.includes(index)).length}
                      readAloud={readAloud}
                      voices={voices}
                      usualVoice={voice}
                      onSwap={swapIn}
                      onVoice={(own) => {
                        // The next ones belong to somebody else: still chosen, these would get that voice too.
                        void changeShown([...picked].map((index) => ({ index, voice: own ?? "" }))).then((saved) => saved && setPicked((now) => now && new Set()));
                      }}
                      onRemove={() => void remove(lines, [...picked])}
                      onClose={() => setPicked(null)}
                    />
                  )}
                  {filter === "removed" && <DubRemovedLines lines={project.removed} language={language} onSeek={seek} onRestore={(wanted) => void restore(project.removed, wanted)} />}
                  <ol ref={list} hidden={filter === "removed"} className="min-h-12 flex-1 overflow-y-auto pb-4" onInput={(e) => { if (isTextFieldTarget(e.target as HTMLElement)) setTyped(true); }} onClick={(e) => chooseRow(e.target)} onFocus={(e) => {
                    setHeld(e.target.closest("li")?.id ?? null);
                    chooseRow(e.target);
                  }}>
                    {shown.map((index) => {
                      const line = lines[index];
                      return (
                        <DubLineRow
                          language={language}
                          key={keys[index]}
                          index={index}
                          line={line}
                          current={index === focused}
                          reviewing={reviewing}
                          readAloud={readAloud}
                          tooLong={tooLong[index]}
                          preview={preview?.key === index ? preview.phase : null}
                          voiceName={line.voice === null ? null : (voices.find((known) => known.id === line.voice)?.name ?? "không còn nữa, hãy chọn lại")}
                          picked={picked ? picked.has(index) : null}
                          onPick={pick}
                          onTools={setTools}
                          onRemove={lines.length > 1 ? removeOne : undefined}
                          onSeek={seek}
                          onChange={change}
                          onPreview={listen}
                        />
                      );
                    })}
                    {shown.length === 0 && <li className="text-muted-foreground p-4">Không có câu nào.</li>}
                  </ol>
                </div>
            }
          >
            <div className="h-full overflow-y-auto pr-5 pb-6 pl-7">
              {project.videoFound && playable ? (
                <DubPlayer ref={player} project={project} lines={lines} onTime={showTime} onFail={fail} />
              ) : (
                <p className="text-muted-foreground text-sm">Không phát được video này trong ứng dụng. Bạn vẫn sửa lời và xuất như thường.</p>
              )}
              {isOdd && check}
              {lines[focused] && (
                <div onInput={(e) => { if (isTextFieldTarget(e.target as HTMLElement)) setTyped(true); }}>
                  <DubLineFocus
                    key={keys[focused]}
                    index={focused}
                    line={lines[focused]}
                    language={language}
                    readAloud={readAloud}
                    voices={voices}
                    usualVoice={voice}
                    preview={preview?.key === focused ? preview.phase : null}
                    takesFocus={chosen.typing}
                    onChange={change}
                    onPreview={listen}
                    onSeek={seek}
                    onTools={setTools}
                    onNext={following < 0 ? undefined : () => setChosen({ index: following, typing: true })}
                  />
                </div>
              )}
              {isThere && project.output && (
                <div className="mt-4 flex items-center gap-3 rounded-xl border py-2 pr-2 pl-3.5">
                  <FilmSlateIcon weight="fill" className={cn("size-5 shrink-0", isSaved ? "text-success" : "text-muted-foreground")} aria-hidden />
                  <div className="min-w-0 flex-1" title={project.output}>
                    <p className="selectable truncate font-medium">{fileName(project.output)}</p>
                    <p className="text-muted-foreground text-sm">
                      {isSaved ? `Video đã lưu, ${fileSize(project.outputBytes ?? 0)}` : reviewing ? "Video đã lưu có bản dịch trước" : "Chưa gồm thay đổi mới, hãy bấm “Xuất video”"}
                    </p>
                  </div>
                  <Button variant="outline" onClick={() => void show()}>
                    <FolderOpenIcon /> Mở thư mục
                  </Button>
                </div>
              )}
              {isSaved && !isOdd && check}
              {project.exported && !isThere && <p className="text-muted-foreground mt-4 text-sm">Tệp video đã xuất không còn ở chỗ cũ. Bấm “Xuất video” để tạo lại.</p>}
            </div>
          </SplitView>
        </div>
      </div>

      {tools !== null && project.lines[tools] && (
        <DubLineTools
          index={tools}
          line={project.lines[tools]}
          next={project.lines[tools + 1]}
          readAloud={readAloud}
          voices={voices}
          usualVoice={voice}
          onEdit={(edit) => {
            setPicked((before) => (before ? new Set() : null));
            setHeld(null);
            lastPicked.current = null;
            return dubbing.editLine(id, lines, edit);
          }}
          onChange={change}
          onClose={() => setTools(null)}
        />
      )}
      <DubExport
        key={`export-${exportOpened}`}
        open={open === "export"}
        onOpenChange={(isOpen) => setOpen(isOpen ? "export" : null)}
        project={project}
        voices={voices}
        initialAdds={exportInitial?.adds}
        initialBurnSubtitles={exportInitial?.burnSubtitles}
        onExport={(choice) => {
          setTyped(false);
          void dubbing.exportVideo(id, choice);
        }}
      />
      <DubOptions
        key={`options-${opened}`}
        open={open === "settings"}
        project={project}
        voices={voices}
        languageTools={languageTools}
        screenTools={screenTools}
        translatesSlowly={translatesSlowly}
        stopForReview={stopForReview}
        onClose={(settings) => {
          setOpen(null);
          if (!isSame(project, settings)) void dubbing.changeSettings(id, settings);
        }}
        onRedo={(settings, redo, stop) => {
          setOpen(null);
          setTyped(false);
          void dubbing.redo(id, settings, redo, stop);
        }}
      />
    </>
  );
}
