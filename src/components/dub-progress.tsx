import { CheckIcon, FilmSlateIcon, SpinnerIcon, XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { AnimatePresence, m } from "motion/react";
import { SPRING_GENTLE, StudioProgress } from "@/components/motion-primitives";
import { Button } from "@/components/ui/button";
import type { RunningDubbing } from "@/hooks/use-dubbing";
import { type DubbingStep, fileUrl, languageName } from "@/lib/dubbing-api";
import { stepsFor } from "@/lib/dub-result";
import { percent } from "@/lib/format";
import { roughDuration } from "@/lib/speech-estimate";

const STEPS: { id: DubbingStep | "review"; name: string }[] = [
  { id: "listen", name: "Chép lời" },
  { id: "translate", name: "Dịch sang tiếng Việt" },
  { id: "read", name: "Đọc và khớp thời gian" },
  { id: "removeVoice", name: "Tách lời gốc khỏi nhạc nền" },
  { id: "mix", name: "Trộn tiếng" },
  { id: "write", name: "Ghi video" },
];
const STEPS_TO_REVIEW: typeof STEPS = [...STEPS.slice(0, 2), { id: "review", name: "Bạn duyệt bản dịch" }];

interface Props {
  running: RunningDubbing;
  /** Path of a frame of the video. */
  picture: string | null;
  /** The queue finishes a step of another video first. */
  waitsForQueue: boolean;
  onCancel: () => void;
}

export function DubProgress({ running, picture, waitsForQueue, onCancel }: Props) {
  const { progress, secondsLeft, cancelling, writing, stopsForReview, adds, language } = running;
  const steps = stopsForReview ? STEPS_TO_REVIEW : STEPS.filter((step) => stepsFor(adds).some((id) => id === step.id) && (step.id !== "write" || writing));
  const nameOf = ({ id, name }: (typeof STEPS)[number]) => (id === "listen" ? `${name} ${languageName(language)}` : name);
  const now = steps.findIndex((step) => step.id === progress?.step);
  const doing = cancelling ? "Đang dừng…" : now < 0 ? (waitsForQueue ? "Chờ hàng đợi làm xong bước đang chạy…" : "Đang chuẩn bị…") : `Bước ${now + 1}/${steps.length}: ${nameOf(steps[now])}`;
  return (
    <div className="animate-scene-enter grid min-h-0 flex-1 grid-cols-[minmax(0,1.5fr)_minmax(17rem,1fr)] gap-9 overflow-y-auto px-7 pt-1 pb-7">
      <div>
        <div className="relative mb-5 grid aspect-video max-h-[55vh] w-full place-items-center overflow-hidden rounded-xl bg-black text-white/60">
          {picture ? <img src={fileUrl(picture)} alt="" className="absolute inset-0 size-full object-contain" /> : <FilmSlateIcon className="size-12" />}
        </div>
        <div className="mb-2 flex items-end gap-4">
          <p className="font-heading text-5xl leading-none font-semibold tabular-nums">{percent(progress?.share ?? 0)}%</p>
          <div className="min-w-0">
            <p className="font-medium">{doing}</p>
            <p className="text-muted-foreground text-sm tabular-nums">{secondsLeft === null ? "Đang tính thời gian còn lại…" : `Còn ${roughDuration(secondsLeft)}`}</p>
          </div>
        </div>
        <StudioProgress value={progress?.share ?? 0} label="Tiến độ lồng tiếng" size="lg" className="mb-3.5" />
        <div className="flex items-start gap-4">
          <p className="text-muted-foreground mr-auto text-sm">Có thể dừng hoặc đóng ứng dụng, lần sau làm tiếp từ chỗ này.</p>
          <Button variant="outline" size="lg" disabled={cancelling} onClick={onCancel}>
            {cancelling ? <SpinnerIcon className="animate-spin" /> : <XIcon />} Dừng
          </Button>
        </div>
      </div>
      <div>
        <p className="sr-only" role="status">
          {now >= 0 && nameOf(steps[now])}
        </p>
        <ol className="grid gap-3">
          {steps.map((step, index) => (
            <li key={step.id} aria-current={index === now ? "step" : undefined} className={cn("flex items-center gap-3.5", index !== now && "text-muted-foreground")}>
              <span
                className={cn(
                  "hexagon grid h-8.5 w-7.5 shrink-0 place-items-center text-sm font-semibold transition-transform duration-200",
                  index === now
                    ? "bg-primary text-primary-foreground scale-105 shadow-(--shadow-primary)"
                    : index < now
                      ? "bg-success-soft text-success"
                      : "bg-muted",
                )}
              >
                {index < now ? <CheckIcon weight="bold" aria-label="Xong" /> : index + 1}
              </span>
              <span className={cn("mr-auto", index === now && "font-medium")}>{nameOf(step)}</span>
              {index === now && progress && <span className="text-sm tabular-nums">{percent(progress.stepShare)}%</span>}
            </li>
          ))}
        </ol>
        {progress !== null && progress.latest.length > 0 && (
          <section aria-label="Vừa dịch xong" className="bg-background/50 mt-7 rounded-2xl border p-4">
            <h2 className="mb-2 text-sm font-semibold tracking-wide uppercase opacity-75">Vừa dịch xong</h2>
            <ul className="grid gap-1">
              <AnimatePresence initial={false}>
                {progress.latest.map(({ en, vi }, index) => (
                  <m.li
                    key={`${en}-${index}`}
                    initial={{ opacity: 0, y: 6 }}
                    animate={{ opacity: 1, y: 0 }}
                    exit={{ opacity: 0 }}
                    transition={SPRING_GENTLE}
                    className="border-t py-2 first:border-t-0 first:pt-0"
                  >
                    <span lang={language === "chinese" ? "zh" : "en"} className="text-muted-foreground block text-xs">{en}</span>
                    <span className="text-sm font-medium">{vi}</span>
                  </m.li>
                ))}
              </AnimatePresence>
            </ul>
          </section>
        )}
      </div>
    </div>
  );
}
