import { FilmSlateIcon, SpinnerIcon } from "@phosphor-icons/react";
import { LookPreview } from "@/components/dub-look";
import { TaskError } from "@/components/task-error";
import { hasSubtitles } from "@/lib/dub-result";
import { type DubbingSettings, fileUrl, type VideoLook } from "@/lib/dubbing-api";

export interface ShownVideo {
  path: string;
  /** Null while the video is being looked at. */
  look: VideoLook | null;
  error: string | null;
}

interface Props {
  video: ShownVideo;
  settings: DubbingSettings;
  onChange: (part: Partial<DubbingSettings>) => void;
  /** The most room it may take, as a CSS length. */
  height: string;
}

/** What the video will look like with the chosen options. */
export function DubSample({ video: { path, look, error }, settings, onChange, height }: Props) {
  const shows = hasSubtitles(settings.adds);
  if (look && shows && settings.burnSubtitles) {
    return <LookPreview key={path} video={path} seconds={look.seconds} look={settings.look} onChange={(look) => onChange({ look })} height={height} />;
  }
  return (
    <div>
      <div className="relative mx-auto grid aspect-video place-items-center overflow-hidden rounded-xl bg-black text-white/70" style={{ maxWidth: `calc(${height} * 16 / 9)` }}>
        {look?.picture ? (
          <img src={fileUrl(look.picture)} alt="Một khung hình của video" className="absolute inset-0 size-full object-contain" />
        ) : look || error ? (
          <FilmSlateIcon className="size-10" />
        ) : (
          <SpinnerIcon className="size-8 animate-spin" aria-label="Đang xem video" />
        )}
        {look && shows && (
          <p className="absolute inset-x-[8%] bottom-[6%] text-center text-lg font-medium text-balance text-white [text-shadow:0_0_4px_#000,0_1px_3px_#000]">Phụ đề tiếng Việt nằm ở đây</p>
        )}
      </div>
      {error ? (
        <div className="mt-3">
          <TaskError message={error} />
        </div>
      ) : (
        <p className="text-muted-foreground mt-3 text-sm">
          {shows ? "Cỡ và màu chữ do trình phát quyết định. Muốn tự chọn thì đổi phụ đề sang “In vào hình”." : "Video này chỉ thêm giọng Việt, hình giữ nguyên."}
        </p>
      )}
    </div>
  );
}
