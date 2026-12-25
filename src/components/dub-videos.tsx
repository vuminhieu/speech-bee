import { FilmSlateIcon, XIcon } from "@phosphor-icons/react";
import { Button } from "@/components/ui/button";
import { fileName } from "@/lib/format";

interface Props {
  videos: string[];
  disabled: boolean;
  onChange: (videos: string[]) => void;
}

/** Several videos the user chose at once, before they are added to the queue. */
export function DubVideos({ videos, disabled, onChange }: Props) {
  return (
    <div className="rounded-2xl border p-3">
      <div className="mb-2 flex items-center gap-3 px-1">
        <p className="mr-auto font-semibold">{videos.length} video</p>
        <Button variant="ghost" size="sm" disabled={disabled} onClick={() => onChange([])}>
          Bỏ hết
        </Button>
      </div>
      <ol className="max-h-72 overflow-y-auto">
        {videos.map((video, index) => (
          <li key={video} className="hover:bg-muted/60 flex items-center gap-2.5 rounded-lg px-1.5 py-1">
            <span className="text-muted-foreground w-6 shrink-0 text-right text-sm tabular-nums">{index + 1}</span>
            <FilmSlateIcon className="text-muted-foreground size-4 shrink-0" aria-hidden />
            <span className="min-w-0 flex-1 truncate" title={video}>
              {fileName(video)}
            </span>
            <Button variant="ghost" size="icon-sm" disabled={disabled} aria-label={`Bỏ ${fileName(video)}`} title="Bỏ video này" onClick={() => onChange(videos.filter((other) => other !== video))}>
              <XIcon />
            </Button>
          </li>
        ))}
      </ol>
    </div>
  );
}
