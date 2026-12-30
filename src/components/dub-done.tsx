import { CheckIcon, CopyIcon, FilmSlateIcon, FolderOpenIcon, PencilSimpleIcon, PlayIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { m } from "motion/react";
import { type ReactNode, useState } from "react";
import { toast } from "sonner";
import { DubCheck } from "@/components/dub-check";
import { DubExport } from "@/components/dub-export";
import { DubPendingExportBanner } from "@/components/dub-pending-export-banner";
import { SPRING_POP } from "@/components/motion-primitives";
import { Button } from "@/components/ui/button";
import type { Voice } from "@/lib/api";
import { DUB_COLUMNS, DUB_PICTURE_HEIGHT } from "@/lib/dub-layout";
import { hasSubtitles, hasVoice, RESULTS } from "@/lib/dub-result";
import { type Dubbing, type ExportChoice, fileUrl, playDubbedVideo, showDubbedVideo, type VideoAdds } from "@/lib/dubbing-api";
import { errorMessage, fileName, fileSize } from "@/lib/format";

interface Props {
  project: Dubbing;
  /** With the number of a line, goes there. */
  onEdit: (line?: number) => void;
  onAccept: () => void;
  voices: Voice[];
  onExport: (choice: ExportChoice) => void;
  onDismissPending: () => void;
}

/** Shown when the video is written: where it is and what can be done with it. */
export function DubDone({ project, voices, onEdit, onAccept, onExport, onDismissPending }: Props) {
  const [exporting, setExporting] = useState(false);
  const [exportOpened, setExportOpened] = useState(0);
  const [exportInitial, setExportInitial] = useState<{ adds: VideoAdds; burnSubtitles: boolean } | null>(null);
  const { id, output, outputBytes, picture, adds, burnSubtitles } = project;
  if (output === null) return null;
  const open = (opening: Promise<void>) => void opening.catch((e) => toast.error(errorMessage(e)));
  const openExport = (initial: { adds: VideoAdds; burnSubtitles: boolean } | null) => {
    setExportInitial(initial);
    setExportOpened((times) => times + 1);
    setExporting(true);
  };
  return (
    <div className={cn("animate-scene-enter min-h-0 flex-1 content-start items-start overflow-y-auto", DUB_COLUMNS)}>
      {project.pendingExport?.recovered && (
        <DubPendingExportBanner
          disabled={!project.videoFound}
          className="col-span-full mb-1"
          onResume={() =>
            openExport({
              adds: project.pendingExport!.adds,
              burnSubtitles: project.pendingExport!.burnSubtitles,
            })
          }
          onDismiss={onDismissPending}
        />
      )}
      <button
        type="button"
        aria-label="Xem video"
        onClick={() => open(playDubbedVideo(id))}
        className="group focus-visible:ring-ring/50 relative mx-auto grid aspect-video w-full cursor-pointer place-items-center overflow-hidden rounded-xl bg-black text-white/60 outline-none focus-visible:ring-3"
        style={{ maxWidth: `calc(${DUB_PICTURE_HEIGHT} * 16 / 9)` }}
      >
        {picture ? (
          <img src={fileUrl(picture)} alt="" className="absolute inset-0 size-full object-contain transition-transform duration-300 group-hover:scale-[1.02]" />
        ) : (
          <FilmSlateIcon className="size-12" />
        )}
        <span className="relative grid size-16 place-items-center rounded-full bg-black/60 text-white backdrop-blur-xs transition-[background-color,transform] duration-200 group-hover:scale-110 group-hover:bg-black/80">
          <PlayIcon weight="fill" className="size-7" />
        </span>
      </button>
      <div className="min-w-0">
        <div className="mb-5 flex items-center gap-3">
          <m.span
            initial={{ scale: 0.6, opacity: 0 }}
            animate={{ scale: 1, opacity: 1 }}
            transition={SPRING_POP}
            className="bg-primary text-primary-foreground grid size-11 shrink-0 place-items-center rounded-full shadow-(--shadow-primary)"
          >
            <CheckIcon weight="bold" className="size-5" />
          </m.span>
          <h2 className="text-xl" role="status">
            {hasVoice(adds) ? "Đã lồng tiếng xong" : "Đã làm vietsub xong"}
          </h2>
        </div>
        <DubCheck project={project} onLine={onEdit} onAccept={onAccept} className="mb-4" />
        <dl className="bg-background/60 mb-6 grid gap-3 rounded-2xl border p-4">
          <Fact name="Tên tệp">
            <span className="font-medium">{fileName(output)}</span>
            {outputBytes !== null && <span className="text-muted-foreground">, {fileSize(outputBytes)}</span>}
          </Fact>
          <Fact name="Video nhận được">
            {RESULTS.find(({ id }) => id === adds)?.name}
            {hasSubtitles(adds) && (burnSubtitles ? ", phụ đề in vào hình" : ", phụ đề là lớp rời")}
          </Fact>
          <Fact name="Nằm trong thư mục">{output.slice(0, -fileName(output).length)}</Fact>
        </dl>
        <div className="grid gap-2.5">
          <Button className="h-11 text-base" onClick={() => open(showDubbedVideo(id))}>
            <FolderOpenIcon weight="fill" className="size-5" /> Mở thư mục chứa video
          </Button>
          <div className="grid grid-cols-2 gap-2.5">
            <Button variant="outline" size="lg" onClick={() => open(playDubbedVideo(id))}>
              <PlayIcon /> Xem video
            </Button>
            <Button
              variant="outline"
              size="lg"
              disabled={!project.videoFound}
              onClick={() => openExport(null)}
            >
              <CopyIcon /> Lưu bản khác…
            </Button>
          </div>
          <Button variant="ghost" size="lg" onClick={() => onEdit()}>
            <PencilSimpleIcon /> Xem và sửa lời
          </Button>
        </div>
      </div>
      <DubExport
        key={`done-export-${exportOpened}`}
        fromDone
        open={exporting}
        onOpenChange={setExporting}
        project={project}
        voices={voices}
        initialAdds={exportInitial?.adds}
        initialBurnSubtitles={exportInitial?.burnSubtitles}
        onExport={onExport}
      />
    </div>
  );
}

function Fact({ name, children }: { name: string; children: ReactNode }) {
  return (
    <div>
      <dt className="text-muted-foreground text-sm">{name}</dt>
      <dd className="selectable [overflow-wrap:anywhere]">{children}</dd>
    </div>
  );
}
