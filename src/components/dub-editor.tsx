import { ArrowsClockwiseIcon, CheckCircleIcon, ExportIcon, FolderOpenIcon, MagnifyingGlassIcon, PencilSimpleIcon, PlayIcon, SlidersHorizontalIcon, TranslateIcon, UsersIcon, WaveformIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { toast } from "sonner";
import { DubExport } from "@/components/dub-export";
import { DubLanguageSwitch } from "@/components/dub-language-switch";
import { DubLineTools } from "@/components/dub-line-tools";
import { DubLineRow } from "@/components/dub-line-row";
import { DubPlayer, type PlayerHandle } from "@/components/dub-player";
import { DubRemake } from "@/components/dub-remake";
import { DubReplace } from "@/components/dub-replace";
import { DubSettings } from "@/components/dub-settings";
import { DubVoiceSelect } from "@/components/dub-voice-select";
import { SplitView } from "@/components/split-view";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import type { DubbingState } from "@/hooks/use-dubbing";
import type { DubbingToolsState } from "@/hooks/use-dubbing-tools";
import { useClipPreview } from "@/hooks/use-clip-preview";
import type { Voice } from "@/lib/api";
import { hasVoice } from "@/lib/dub-result";
import { between } from "@/lib/dub-line-edit";
import { type LineFilter, lineAt, linesFor, mayBeTooLong, needsTranslation, passes } from "@/lib/dub-lines";
import { aheadText, canRemake, soundNotice } from "@/lib/dub-state";
import { type Dubbing, type DubbingSettings, type DubLine, type LineChange, previewDubbingLine, type ReadAhead, showDubbedVideo } from "@/lib/dubbing-api";
import { errorMessage, fileSize } from "@/lib/format";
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

interface Props {
  /** Holds the buttons for the whole video. */
  actions: HTMLElement | null;
  project: Dubbing;
  dubbing: DubbingState;
  chineseTools: DubbingToolsState;
  voices: Voice[];
  /** How far the translation was read before the approval. */
  ahead: ReadAhead | null;
  /** For a video of the queue, which makes the rest by itself. */
  onApprove?: () => void;
}

/** The voice all of them have, or null. */
function sameVoice(picked: ReadonlySet<number>, lines: DubLine[]): string | null {
  const [first, ...others] = [...picked].map((index) => lines[index]?.voice ?? null);
  return others.every((voice) => voice === first) ? (first ?? null) : null;
}

export function DubEditor({ actions, project, dubbing, chineseTools, voices, ahead, onApprove }: Props) {
  const { id, language, kind, notes, names, voice, originalVoice, adds, burnSubtitles, look, waitsForReview: reviewing } = project;
  const readAloud = hasVoice(adds);
  const videoSeconds = project.source?.seconds ?? Number.POSITIVE_INFINITY;
  const lines = useMemo(() => linesFor(adds, project.lines, videoSeconds), [adds, project.lines, videoSeconds]);
  const player = useRef<PlayerHandle>(null);
  const [playable, setPlayable] = useState(true);
  const [now, setNow] = useState(-1);
  const [chosenFilter, setFilter] = useState<LineFilter>("all");
  /** The line that had the cursor last. It stays when a change takes it out of the filter, because the user may still type in it. */
  const [held, setHeld] = useState<string | null>(null);
  const [open, setOpen] = useState<"settings" | "export" | "remake" | null>(null);
  /** Typed text is only saved when the cursor leaves it. The button must be there before, or clicking it would miss. */
  const [typed, setTyped] = useState(false);
  const [replacing, setReplacing] = useState(false);
  /** The line whose rarely needed tools are open. */
  const [tools, setTools] = useState<number | null>(null);
  /** Lines that get another voice together. Null while none are being chosen. */
  const [picked, setPicked] = useState<ReadonlySet<number> | null>(null);
  const lastPicked = useRef(0);
  const [settings, setSettings] = useState<DubbingSettings>({ kind, notes, names, voice, originalVoice, adds, burnSubtitles, look });
  const { preview, toggle } = useClipPreview();
  const filters = !readAloud ? SUBTITLE_FILTERS : reviewing ? REVIEW_FILTERS : FILTERS;
  const filter = filters.some(({ id }) => id === chosenFilter) ? chosenFilter : "all";
  const tooLong = useMemo(() => lines.map((line, index) => reviewing && readAloud && mayBeTooLong(line, lines[index + 1])), [lines, reviewing, readAloud]);
  const counts = useMemo(
    () => Object.fromEntries(filters.map(({ id }) => [id, lines.filter((line, index) => passes(line, id, tooLong[index])).length])),
    [filters, lines, tooLong],
  );
  const untranslated = useMemo(() => lines.filter(needsTranslation).length, [lines]);
  const { changeLines } = dubbing;

  const seek = useCallback((seconds: number) => player.current?.play(seconds), []);
  const change = useCallback((lineChange: LineChange) => changeLines(id, () => [lineChange]), [changeLines, id]);
  const listen = useCallback((index: number, text: string, own: string | null) => void toggle(index, () => previewDubbingLine(text, own ?? voice)), [toggle, voice]);
  const pick = useCallback((index: number, range: boolean) => {
    const from = lastPicked.current;
    lastPicked.current = index;
    setPicked((before) => {
      const next = new Set(before);
      // With Shift everything in between is chosen, like in lists of files.
      if (range) for (const each of between(from, index)) next.add(each);
      else if (!next.delete(index)) next.add(index);
      return next;
    });
  }, []);
  const showTime = useCallback((seconds: number) => setNow(lineAt(lines, seconds)), [lines]);
  const fail = useCallback(() => setPlayable(false), []);

  // Whatever was typed before is in a video that was just written.
  useEffect(() => setTyped(false), [project.exported, project.output]);

  // It may be another file, or back in its place.
  useEffect(() => setPlayable(true), [project.video, project.videoFound]);

  const list = useRef<HTMLOListElement>(null);
  useEffect(() => {
    // Not while the user types somewhere in the list.
    if (list.current?.contains(document.activeElement)) return;
    document.getElementById(`dub-line-${now}`)?.scrollIntoView({ block: "nearest" });
  }, [now]);

  const changeSettings = (part: Partial<DubbingSettings>) => {
    const next = { ...settings, ...part };
    setSettings(next);
    // Text is saved when the window closes, not for every letter. So is the result: looking at another one would already
    // mark the finished video as old.
    if (part.kind !== undefined || part.voice !== undefined || part.originalVoice !== undefined) void dubbing.changeSettings(id, { ...next, adds, burnSubtitles, look });
  };
  const openSettings = () => {
    // An export may have chosen another result.
    setSettings((previous) => ({ ...previous, adds, burnSubtitles }));
    setOpen("settings");
  };
  const closeSettings = () => {
    setOpen(null);
    const isOther = settings.adds !== adds || settings.burnSubtitles !== burnSubtitles || JSON.stringify(settings.look) !== JSON.stringify(look);
    if (isOther || settings.notes !== notes || settings.names !== names) void dubbing.changeSettings(id, settings);
  };

  const show = () => showDubbedVideo(id).catch((e) => toast.error(errorMessage(e)));
  const isThere = project.output !== null && project.outputBytes !== null;
  const isSaved = isThere && project.exported;
  const notice = soundNotice(project);
  const remakes = canRemake(project) && (!project.exported || typed);
  const isGone = (id: string) => !voices.some((known) => known.id === id);
  const noVoice = readAloud && (isGone(voice) || lines.some((line) => line.voice !== null && !line.skip && isGone(line.voice)));

  return (
    <>
      {actions &&
        createPortal(
          <>
            {isThere && (
              <Button variant="outline" size="lg" aria-label="Mở thư mục" title="Mở thư mục" onClick={() => void show()}>
                {/* The title of the video needs the room more. */}
                <FolderOpenIcon /> <span className="max-[80rem]:hidden">Mở thư mục</span>
              </Button>
            )}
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
              <>
                {remakes && (
                  <Button size="lg" className="px-4" disabled={!project.videoFound} onClick={() => void dubbing.settled().then(() => setOpen("remake"))}>
                    <ArrowsClockwiseIcon weight="bold" /> Tạo lại video
                  </Button>
                )}
                {/* Last, so that it stays under the mouse when the other one appears. */}
                <Button size="lg" variant={remakes ? "outline" : "default"} className="px-4" disabled={!project.videoFound} onClick={() => setOpen("export")}>
                  <ExportIcon weight="fill" /> Xuất video
                </Button>
              </>
            )}
          </>,
          actions,
        )}
      <SplitView
        id="dub-lines"
        label="Lời từng câu"
        narrow="keep"
        size={LINES}
        side={
            <div className="flex min-h-0 flex-1 flex-col pr-4 pl-4">
              <div className="flex flex-wrap items-center gap-1.5">
                {filters.map(({ id, name }) => (
                  <button
                    key={id}
                    type="button"
                    aria-pressed={filter === id}
                    onClick={() => {
                      setFilter(id);
                      setHeld(null);
                    }}
                    className={cn(
                      "hover:bg-muted focus-visible:ring-ring/50 h-7 rounded-full border px-2.5 text-[0.8125rem] tabular-nums outline-none focus-visible:ring-3",
                      filter === id && "bg-foreground text-background hover:bg-foreground border-transparent",
                    )}
                  >
                    {name} {counts[id].toLocaleString("vi-VN")}
                  </button>
                ))}
              </div>
              <div className="flex flex-wrap items-center gap-x-2 gap-y-1 pt-1.5 pb-2">
                <p className="text-muted-foreground flex min-w-0 grow basis-60 items-start gap-1.5 text-[0.8125rem] leading-snug text-balance">
                  <PencilSimpleIcon className="mt-0.5 size-3.5 shrink-0" />
                  <span title="Shift+Enter: xuống dòng. Esc: bỏ chữ vừa gõ.">Bấm ô chữ để sửa, Enter sang câu sau</span>
                </p>
                {readAloud && (
                  <Button
                    variant="ghost"
                    size="sm"
                    className="ml-auto shrink-0"
                    aria-expanded={picked !== null}
                    onClick={() => setPicked(picked ? null : new Set())}
                  >
                    <UsersIcon /> Nhiều giọng
                  </Button>
                )}
                <Button variant="ghost" size="sm" className={cn("shrink-0", !readAloud && "ml-auto")} aria-expanded={replacing} onClick={() => setReplacing(!replacing)}>
                  <MagnifyingGlassIcon /> Tìm và thay
                </Button>
              </div>
              {replacing && <DubReplace lines={lines} onReplace={(changesFor) => changeLines(id, (newest) => changesFor(linesFor(adds, newest, videoSeconds)))} />}
              {picked && (
                <div className="bg-accent/50 mb-2 flex flex-wrap items-center gap-2 rounded-lg px-3 py-2 text-sm">
                  <p className="mr-auto tabular-nums" role="status">
                    {picked.size === 0 ? "Đánh dấu các câu của một nhân vật. Giữ Shift để chọn cả đoạn." : `Đã chọn ${picked.size.toLocaleString("vi-VN")} câu, đọc bằng:`}
                  </p>
                  {picked.size > 0 && (
                    <DubVoiceSelect
                      // Starts over for every choice, so that the same voice can be given twice.
                      key={[...picked].join()}
                      label="Giọng cho các câu đã chọn"
                      className="w-56"
                      voices={voices}
                      usual={voice}
                      value={sameVoice(picked, lines)}
                      onChange={(own) => {
                        const chosen = [...picked];
                        void changeLines(id, () => chosen.map((index) => ({ index, voice: own ?? "" })));
                      }}
                    />
                  )}
                  <Button variant="ghost" size="sm" onClick={() => setPicked(null)}>
                    Xong
                  </Button>
                </div>
              )}
              <ol ref={list} className="min-h-0 flex-1 overflow-y-auto pb-4" onInput={() => setTyped(true)} onFocus={(e) => setHeld(e.target.closest("li")?.id ?? null)}>
                {lines.map(
                  (line, index) =>
                    (passes(line, filter, tooLong[index]) || held === `dub-line-${index}`) && (
                      <DubLineRow
                        language={language}
                        key={index}
                        index={index}
                        line={line}
                        current={index === now}
                        reviewing={reviewing}
                        readAloud={readAloud}
                        tooLong={tooLong[index]}
                        preview={preview?.key === index ? preview.phase : null}
                        voiceName={line.voice === null ? null : (voices.find((known) => known.id === line.voice)?.name ?? "không còn nữa, hãy chọn lại")}
                        picked={picked ? picked.has(index) : null}
                        onPick={pick}
                        onTools={setTools}
                        onSeek={seek}
                        onChange={change}
                        onPreview={listen}
                      />
                    ),
                )}
                {counts[filter] === 0 && held === null && <li className="text-muted-foreground p-4">Không có câu nào.</li>}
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
          {reviewing && (
            <div className="bg-accent/50 mt-4 rounded-lg px-3 py-2.5 text-sm" role="status">
              <p className="font-medium">{untranslated > 0 ? `${untranslated.toLocaleString("vi-VN")} câu chờ dịch lại` : "Bản dịch chờ bạn duyệt"}</p>
              <p>
                {untranslated > 0
                  ? "Sửa hết các câu gốc cần sửa rồi dịch lại một lượt, hoặc tự viết câu tiếng Việt."
                  : `Sửa lời ở bảng bên cạnh, chữ được lưu ngay. ${
                      noVoice
                        ? "Có giọng đọc không còn nữa. Hãy chọn giọng khác trong “Tùy chọn”, hoặc ở câu có ghi tên giọng, rồi mới duyệt."
                        : readAloud
                          ? "Duyệt xong giọng Việt mới được ghép vào video."
                          : project.output
                            ? "Duyệt xong hãy bấm “Tạo lại video”."
                            : "Duyệt xong phụ đề mới được ghi vào video."
                    }`}
              </p>
            </div>
          )}
          {/* Not a status: it would be read out with every line. */}
          {ahead && <p className="text-muted-foreground mt-3 text-sm tabular-nums">{aheadText(ahead)}</p>}
          {notice && (
            <div className="bg-accent/50 mt-4 flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm">
              <p className="mr-auto">{notice.text}</p>
              <Button variant="outline" disabled={!project.videoFound} onClick={() => void dubbing[notice.action](id)}>
                {notice.action === "run" ? <PlayIcon /> : <WaveformIcon />} {notice.button}
              </Button>
            </div>
          )}
          {isThere && (
            <p className="text-muted-foreground mt-4 text-sm">
              {isSaved ? `Video đã lưu, ${fileSize(project.outputBytes ?? 0)}:` : reviewing ? "Video đã lưu có bản dịch trước:" : "Video đã lưu chưa có thay đổi mới, hãy bấm “Tạo lại video”:"}{" "}
              <span className="selectable [overflow-wrap:anywhere]">{project.output}</span>
            </p>
          )}
          {project.exported && !isThere && <p className="text-muted-foreground mt-4 text-sm">Tệp video đã xuất không còn ở chỗ cũ. Bấm “Xuất video” để tạo lại.</p>}
        </div>
      </SplitView>

      {tools !== null && project.lines[tools] && (
        <DubLineTools
          index={tools}
          line={project.lines[tools]}
          next={project.lines[tools + 1]}
          readAloud={readAloud}
          voices={voices}
          usualVoice={voice}
          onEdit={(edit) => {
            // The numbers of the lines change.
            setPicked((before) => (before ? new Set() : null));
            setHeld(null);
            return dubbing.editLine(id, edit);
          }}
          onChange={change}
          onClose={() => setTools(null)}
        />
      )}
      <DubExport
        // The options may have changed what is offered first.
        key={`${adds}-${burnSubtitles}`}
        open={open === "export"}
        onOpenChange={(isOpen) => setOpen(isOpen ? "export" : null)}
        project={project}
        voices={voices}
        onExport={(adds, burn) => void dubbing.exportVideo(id, adds, burn)}
      />
      <DubRemake
        open={open === "remake"}
        onOpenChange={(isOpen) => {
          setOpen(isOpen ? "remake" : null);
          setTyped(false);
        }}
        project={project}
        voices={voices}
        onRemake={(replace) => void dubbing.remake(id, replace)}
      />
      <Dialog open={open === "settings"} onOpenChange={(isOpen) => !isOpen && closeSettings()}>
        <DialogContent title="Tùy chọn">
          <DialogDescription className="sr-only">Video nhận được, cách đọc và cách dịch</DialogDescription>
          <DubSettings
            language={language}
            settings={settings}
            voices={voices}
            sample={project.videoFound ? { video: project.video, seconds: project.source?.seconds ?? null } : null}
            onChange={changeSettings}
          />
          <Button
            className="mt-5 w-full"
            size="lg"
            variant="outline"
            disabled={!project.videoFound}
            onClick={() => {
              setOpen(null);
              void dubbing.translateAgain(id, settings);
            }}
          >
            <TranslateIcon /> Dịch lại theo tên và ghi chú
          </Button>
          <p className="text-muted-foreground mt-2 text-sm">Câu bạn đã tự sửa được giữ nguyên. Dịch xong sẽ dừng để bạn duyệt.</p>
          <div className="mt-5 border-t pt-4">
            <DubLanguageSwitch
              project={project}
              chineseTools={chineseTools}
              onListen={(language) => {
                setOpen(null);
                void dubbing.listenAgain(id, language, settings);
              }}
            />
          </div>
        </DialogContent>
      </Dialog>
    </>
  );
}
