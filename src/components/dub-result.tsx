import { DubLook } from "@/components/dub-look";
import { SegmentedChoice } from "@/components/segmented-choice";
import { hasSubtitles, RESULTS } from "@/lib/dub-result";
import type { SubtitleLook } from "@/lib/dub-look";
import type { DubbingSettings } from "@/lib/dubbing-api";

const FORMS = [
  { id: "layer", name: "Lớp rời", about: "Hình giống hệt bản gốc, kèm một tệp .srt. Bật tắt được khi xem, có thể không hiện khi đăng lên mạng." },
  { id: "drawn", name: "In vào hình", about: "Luôn hiện, kể cả khi đăng lên mạng. Hình phải nén lại." },
] as const;

type Result = Pick<DubbingSettings, "adds" | "burnSubtitles">;

interface Props {
  value: Result;
  onChange: (part: Partial<Result>) => void;
  /** Leaves out how they look when it is missing. */
  sample?: { video: string | null; seconds: number | null; look: SubtitleLook; onLook: (look: SubtitleLook) => void };
}

/** Voice, subtitles or both, and how the subtitles are put into the video. */
export function DubResult({ value: { adds, burnSubtitles }, onChange, sample }: Props) {
  const form = FORMS[burnSubtitles ? 1 : 0];
  return (
    <>
      <div>
        <SegmentedChoice label="Video nhận được" options={RESULTS} value={adds} onChange={(adds) => onChange({ adds })} />
        <p className="text-muted-foreground mt-1.5 text-sm">{RESULTS.find(({ id }) => id === adds)?.about}</p>
      </div>
      {hasSubtitles(adds) && (
        <div>
          <SegmentedChoice label="Phụ đề" options={[...FORMS]} value={form.id} onChange={(id) => onChange({ burnSubtitles: id === "drawn" })} />
          <p className="text-muted-foreground mt-1.5 text-sm">{form.about}</p>
          {burnSubtitles && sample && <DubLook video={sample.video} seconds={sample.seconds} look={sample.look} onChange={sample.onLook} />}
        </div>
      )}
    </>
  );
}
