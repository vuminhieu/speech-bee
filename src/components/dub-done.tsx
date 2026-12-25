import { CheckIcon, CopyIcon, FilmSlateIcon, FolderOpenIcon, PencilSimpleIcon, PlayIcon } from "@phosphor-icons/react";
import { type ReactNode, useState } from "react";
import { toast } from "sonner";
import { DubExport } from "@/components/dub-export";
import { Button } from "@/components/ui/button";
import { type Dubbing, fileUrl, playDubbedVideo, showDubbedVideo } from "@/lib/dubbing-api";
import { errorMessage, fileName, fileSize } from "@/lib/format";

interface Props {
  project: Dubbing;
  onEdit: () => void;
  onExport: (burn: boolean) => void;
}

/** Shown when the video is written: where it is and what can be done with it. */
export function DubDone({ project, onEdit, onExport }: Props) {
  const [exporting, setExporting] = useState(false);
  const { id, output, outputBytes, picture, burnSubtitles } = project;
  if (output === null) return null;
  const open = (opening: Promise<void>) => void opening.catch((e) => toast.error(errorMessage(e)));
  return (
    <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1.3fr)_minmax(20rem,1fr)] items-start gap-9 overflow-y-auto px-7 pt-1 pb-7">
      <button
        type="button"
        aria-label="Xem video"
        onClick={() => open(playDubbedVideo(id))}
        className="group focus-visible:ring-ring/50 relative grid aspect-video max-h-[60vh] w-full place-items-center overflow-hidden rounded-xl bg-black text-white/60 outline-none focus-visible:ring-3"
      >
        {picture ? <img src={fileUrl(picture)} alt="" className="absolute inset-0 size-full object-contain" /> : <FilmSlateIcon className="size-12" />}
        <span className="relative grid size-16 place-items-center rounded-full bg-black/60 text-white group-hover:bg-black/80">
          <PlayIcon weight="fill" className="size-7" />
        </span>
      </button>
      <div className="min-w-0">
        <div className="mb-5 flex items-center gap-3">
          <span className="hexagon bg-primary text-primary-foreground grid h-10 w-9 shrink-0 place-items-center">
            <CheckIcon weight="bold" className="size-5" />
          </span>
          <h2 className="text-xl" role="status">
            Đã lồng tiếng xong
          </h2>
        </div>
        <dl className="mb-6 grid gap-3">
          <Fact name="Tên tệp">
            <span className="font-medium">{fileName(output)}</span>
            {outputBytes !== null && <span className="text-muted-foreground">, {fileSize(outputBytes)}</span>}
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
            <Button variant="outline" size="lg" disabled={!project.videoFound} onClick={() => setExporting(true)}>
              <CopyIcon /> Lưu bản khác…
            </Button>
          </div>
          <Button variant="ghost" size="lg" onClick={onEdit}>
            <PencilSimpleIcon /> Xem và sửa lời
          </Button>
        </div>
      </div>
      <DubExport open={exporting} onOpenChange={setExporting} burnedBefore={burnSubtitles} onExport={onExport} />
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
