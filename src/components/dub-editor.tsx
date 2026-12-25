import { ExportIcon, FolderOpenIcon, MagnifyingGlassIcon, PlayIcon, SlidersHorizontalIcon, TranslateIcon, WaveformIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { toast } from "sonner";
import { DubExport } from "@/components/dub-export";
import { DubLineRow } from "@/components/dub-line-row";
import { DubPlayer, type PlayerHandle } from "@/components/dub-player";
import { DubReplace } from "@/components/dub-replace";
import { DubSettings } from "@/components/dub-settings";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription } from "@/components/ui/dialog";
import type { DubbingState } from "@/hooks/use-dubbing";
import { useLinePreview } from "@/hooks/use-line-preview";
import type { Voice } from "@/lib/api";
import { type LineFilter, lineAt, passes } from "@/lib/dub-lines";
import { soundNotice } from "@/lib/dub-state";
import { type Dubbing, type DubbingSettings, type LineChange, showDubbedVideo } from "@/lib/dubbing-api";
import { errorMessage, fileSize } from "@/lib/format";

const FILTERS: { id: LineFilter; name: string }[] = [
  { id: "all", name: "Tất cả" },
  { id: "problems", name: "Cần xem" },
  { id: "shortened", name: "Đã rút gọn" },
];

interface Props {
  /** Holds the buttons for the whole video. */
  actions: HTMLElement | null;
  project: Dubbing;
  dubbing: DubbingState;
  voices: Voice[];
}

export function DubEditor({ actions, project, dubbing, voices }: Props) {
  const { id, lines, kind, notes, names, voice, originalVoice } = project;
  const player = useRef<PlayerHandle>(null);
  const [playable, setPlayable] = useState(true);
  const [now, setNow] = useState(-1);
  const [filter, setFilter] = useState<LineFilter>("all");
  const [open, setOpen] = useState<"settings" | "export" | null>(null);
  const [replacing, setReplacing] = useState(false);
  const [settings, setSettings] = useState<DubbingSettings>({ kind, notes, names, voice, originalVoice });
  const { preview, toggle } = useLinePreview(voice);
  const counts = useMemo(() => Object.fromEntries(FILTERS.map(({ id }) => [id, lines.filter((line) => passes(line, id)).length])), [lines]);
  const { changeLines } = dubbing;

  const seek = useCallback((seconds: number) => player.current?.play(seconds), []);
  const change = useCallback((lineChange: LineChange) => changeLines(id, () => [lineChange]), [changeLines, id]);
  const listen = useCallback((index: number, text: string) => void toggle(index, text), [toggle]);
  const showTime = useCallback((seconds: number) => setNow(lineAt(lines, seconds)), [lines]);
  const fail = useCallback(() => setPlayable(false), []);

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
    // Text is saved when the window closes, not for every letter.
    if (part.notes === undefined && part.names === undefined) void dubbing.changeSettings(id, next);
  };
  const closeSettings = () => {
    setOpen(null);
    if (settings.notes !== notes || settings.names !== names) void dubbing.changeSettings(id, settings);
  };

  const show = () => showDubbedVideo(id).catch((e) => toast.error(errorMessage(e)));
  const isThere = project.output !== null && project.outputBytes !== null;
  const isSaved = isThere && project.exported;
  const notice = soundNotice(project);

  return (
    <>
      {actions &&
        createPortal(
          <>
            {isThere && (
              <Button variant="outline" size="lg" onClick={() => void show()}>
                <FolderOpenIcon /> Mở thư mục
              </Button>
            )}
            <Button variant="outline" size="lg" onClick={() => setOpen("settings")}>
              <SlidersHorizontalIcon /> Giọng và ghi chú
            </Button>
            <Button size="lg" className="px-4" disabled={!project.videoFound} onClick={() => setOpen("export")}>
              <ExportIcon weight="fill" /> Xuất video
            </Button>
          </>,
          actions,
        )}
      <div className="grid h-full grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] gap-6 pr-4 pl-7">
        <div className="min-h-0 overflow-y-auto pb-6">
          {project.videoFound && playable ? (
            <DubPlayer ref={player} project={project} onTime={showTime} onFail={fail} />
          ) : (
            <p className="text-muted-foreground text-sm">Không phát được video này trong ứng dụng. Bạn vẫn sửa lời, nghe từng câu và xuất như thường.</p>
          )}
          {notice && (
            <div className="bg-accent/50 mt-4 flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm">
              <p className="mr-auto">{notice.text}</p>
              <Button variant="outline" disabled={!project.videoFound} onClick={() => void dubbing[notice.action](id)}>
                {notice.action === "makeSound" ? <WaveformIcon /> : <PlayIcon />} {notice.button}
              </Button>
            </div>
          )}
          {isThere && (
            <p className="text-muted-foreground mt-4 text-sm">
              {isSaved ? `Video đã lưu, ${fileSize(project.outputBytes ?? 0)}:` : "Video đã lưu chưa có thay đổi mới, hãy xuất lại:"}{" "}
              <span className="selectable [overflow-wrap:anywhere]">{project.output}</span>
            </p>
          )}
          {project.exported && !isThere && <p className="text-muted-foreground mt-4 text-sm">Tệp video đã xuất không còn ở chỗ cũ. Bấm “Xuất video” để tạo lại.</p>}
        </div>

        <section className="flex min-h-0 flex-col" aria-label="Lời từng câu">
          <div className="flex flex-wrap items-center gap-1.5 pb-3">
            {FILTERS.map(({ id, name }) => (
              <button
                key={id}
                type="button"
                aria-pressed={filter === id}
                onClick={() => setFilter(id)}
                className={cn(
                  "hover:bg-muted focus-visible:ring-ring/50 h-7 rounded-full border px-2.5 text-[0.8125rem] tabular-nums outline-none focus-visible:ring-3",
                  filter === id && "bg-foreground text-background hover:bg-foreground border-transparent",
                )}
              >
                {name} {counts[id].toLocaleString("vi-VN")}
              </button>
            ))}
            <Button variant="ghost" size="sm" className="ml-auto" aria-expanded={replacing} onClick={() => setReplacing(!replacing)}>
              <MagnifyingGlassIcon /> Tìm và thay
            </Button>
          </div>
          {replacing && <DubReplace lines={lines} onReplace={(changesFor) => changeLines(id, changesFor)} />}
          <ol ref={list} className="min-h-0 flex-1 overflow-y-auto pb-4">
            {lines.map(
              (line, index) =>
                passes(line, filter) && (
                  <DubLineRow
                    key={index}
                    index={index}
                    line={line}
                    current={index === now}
                    preview={preview?.index === index ? preview.phase : null}
                    onSeek={seek}
                    onChange={change}
                    onPreview={listen}
                  />
                ),
            )}
            {counts[filter] === 0 && <li className="text-muted-foreground p-4">Không có câu nào.</li>}
          </ol>
        </section>
      </div>

      <DubExport open={open === "export"} onOpenChange={(isOpen) => setOpen(isOpen ? "export" : null)} burnedBefore={project.burnSubtitles} onExport={(burn) => void dubbing.exportVideo(id, burn)} />
      <Dialog open={open === "settings"} onOpenChange={(isOpen) => !isOpen && closeSettings()}>
        <DialogContent title="Giọng và ghi chú">
          <DialogDescription className="sr-only">Cách đọc và cách dịch của video này</DialogDescription>
          <DubSettings settings={settings} voices={voices} onChange={changeSettings} />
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
          <p className="text-muted-foreground mt-2 text-sm">Câu bạn đã tự sửa được giữ nguyên.</p>
        </DialogContent>
      </Dialog>
    </>
  );
}
