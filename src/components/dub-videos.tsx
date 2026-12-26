import { FilmSlateIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { Button } from "@/components/ui/button";
import { fileName } from "@/lib/format";

interface Props {
  videos: string[];
  /** The one shown beside the options. */
  shown: string | null;
  onShow: (video: string) => void;
  disabled: boolean;
  onChange: (videos: string[]) => void;
}

/** Several videos the user chose at once, before they are added to the queue. */
export function DubVideos({ videos, shown, onShow, disabled, onChange }: Props) {
  return (
    <div className="rounded-2xl border p-3">
      <div className="mb-2 flex items-center gap-3 px-1">
        <p className="mr-auto font-semibold">{videos.length} video</p>
        <Button variant="ghost" size="sm" disabled={disabled} onClick={() => onChange([])}>
          Bỏ hết
        </Button>
      </div>
      <ol className="max-h-64 overflow-y-auto">
        {videos.map((video, index) => (
          <li key={video} className={cn("flex items-center gap-1 rounded-lg pr-1", video === shown ? "bg-accent text-accent-foreground" : "hover:bg-muted/60")}>
            <button
              type="button"
              aria-pressed={video === shown}
              title={video}
              onClick={() => onShow(video)}
              className="focus-visible:ring-ring/50 flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-lg px-1.5 py-1.5 text-left outline-none focus-visible:ring-3"
            >
              <span className="w-6 shrink-0 text-right text-sm tabular-nums opacity-75">{index + 1}</span>
              <FilmSlateIcon weight={video === shown ? "fill" : "regular"} className="size-4 shrink-0 opacity-75" aria-hidden />
              <span className="truncate">{fileName(video)}</span>
            </button>
            <Button variant="ghost" size="icon-sm" disabled={disabled} aria-label={`Bỏ ${fileName(video)}`} title="Bỏ video này" onClick={() => onChange(videos.filter((other) => other !== video))}>
              <XIcon />
            </Button>
          </li>
        ))}
      </ol>
    </div>
  );
}
