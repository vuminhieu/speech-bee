import { ClosedCaptioningIcon, type Icon, MicrophoneIcon, SubtitlesIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { useId } from "react";
import { SegmentedChoice } from "@/components/segmented-choice";
import { hasSubtitles, RESULTS } from "@/lib/dub-result";
import type { DubbingSettings, VideoAdds } from "@/lib/dubbing-api";

const ICONS: Record<VideoAdds, Icon> = { both: ClosedCaptioningIcon, subtitles: SubtitlesIcon, voice: MicrophoneIcon };

const FORMS = [
  { id: "layer", name: "Lớp rời", about: "Hình giống hệt bản gốc, kèm một tệp .srt. Bật tắt được khi xem, có thể không hiện khi đăng lên mạng." },
  { id: "drawn", name: "In vào hình", about: "Luôn hiện, kể cả khi đăng lên mạng. Hình phải nén lại." },
] as const;

type Result = Pick<DubbingSettings, "adds" | "burnSubtitles">;

interface Props {
  value: Result;
  onChange: (part: Partial<Result>) => void;
}

/** Voice, subtitles or both, and how the subtitles are put into the video. */
export function DubResult({ value, onChange }: Props) {
  return (
    <>
      <ResultCards value={value.adds} onChange={(adds) => onChange({ adds })} />
      {hasSubtitles(value.adds) && <SubtitleForm burn={value.burnSubtitles} onChange={(burnSubtitles) => onChange({ burnSubtitles })} />}
    </>
  );
}

export function ResultCards({ value, onChange }: { value: VideoAdds; onChange: (adds: VideoAdds) => void }) {
  const group = useId();
  return (
    <fieldset>
      <legend className="mb-1.5 text-sm font-medium">Video nhận được</legend>
      <div className="grid grid-cols-3 gap-2">
        {RESULTS.map(({ id, name }) => {
          const ResultIcon = ICONS[id];
          const chosen = id === value;
          return (
            <label
              key={id}
              className={cn(
                "has-focus-visible:ring-ring/50 grid cursor-pointer justify-items-center gap-1 rounded-xl border px-2 py-2.5 text-center text-sm transition-colors duration-150 has-focus-visible:ring-3",
                chosen ? "border-ring bg-accent text-accent-foreground font-medium" : "bg-surface-elevated/70 text-muted-foreground hover:border-ring/40 hover:text-foreground",
              )}
            >
              <input type="radio" name={group} className="sr-only" checked={chosen} onChange={() => onChange(id)} />
              <ResultIcon weight={chosen ? "fill" : "regular"} className="size-6" aria-hidden />
              {name}
            </label>
          );
        })}
      </div>
      <p className="text-muted-foreground mt-1.5 text-sm">{RESULTS.find(({ id }) => id === value)?.about}</p>
    </fieldset>
  );
}

export function SubtitleForm({ burn, onChange }: { burn: boolean; onChange: (burn: boolean) => void }) {
  const form = FORMS[burn ? 1 : 0];
  return (
    <div>
      <SegmentedChoice label="Phụ đề" options={[...FORMS]} value={form.id} onChange={(id) => onChange(id === "drawn")} />
      <p className="text-muted-foreground mt-1.5 text-sm">{form.about}</p>
    </div>
  );
}
