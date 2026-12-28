import { CheckCircleIcon, CheckIcon, PlayIcon, WarningIcon } from "@phosphor-icons/react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { describeProblem, lineOf, problemsOf } from "@/lib/dub-check";
import { type Dubbing, playDubbedVideo } from "@/lib/dubbing-api";
import { errorMessage } from "@/lib/format";
import { cn } from "cn";

interface Props {
  project: Dubbing;
  /** Goes to the line that is not heard. */
  onLine: (index: number) => void;
  /** The user looked and finds the video right. */
  onAccept: () => void;
  className?: string;
}

/** What the app found when it looked into the finished video. Nothing when it did not look. */
export function DubCheck({ project, onLine, onAccept, className }: Props) {
  const problems = problemsOf(project);
  if (problems === null) return null;
  if (problems.length === 0) {
    return (
      <p className={cn("text-muted-foreground flex items-center gap-1.5 text-sm", className)}>
        <CheckIcon weight="bold" className="text-success size-3.5 shrink-0" aria-hidden /> Đã kiểm hình và tiếng
      </p>
    );
  }
  return (
    <section aria-label="Kết quả kiểm video" className={cn("bg-warning-soft rounded-xl px-4 py-3 text-sm", className)}>
      <p className="flex items-center gap-2 font-medium">
        <WarningIcon weight="fill" className="text-warning size-4 shrink-0" aria-hidden /> Nên xem lại {problems.length} chỗ trước khi dùng video này
      </p>
      <ul className="my-2 max-h-48 overflow-y-auto">
        {problems.map((problem) => {
          const { when, what } = describeProblem(problem);
          const line = lineOf(problem, project.lines);
          return (
            <li key={`${problem.fault} ${problem.from}`} className="flex min-h-8 flex-wrap items-center gap-x-3">
              <span className="font-medium tabular-nums">{when}</span>
              <span>{what}</span>
              {line !== null && (
                <Button variant="ghost" size="xs" aria-label={`Tới câu ${line + 1}, ${when}`} onClick={() => onLine(line)}>
                  Tới câu này
                </Button>
              )}
            </li>
          );
        })}
      </ul>
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1.5">
        <Button variant="outline" size="sm" onClick={() => void playDubbedVideo(project.id).catch((e) => toast.error(errorMessage(e)))}>
          <PlayIcon /> Xem video
        </Button>
        <Button variant="outline" size="sm" onClick={onAccept}>
          <CheckCircleIcon /> Đã xem, video ổn
        </Button>
        <p className="text-muted-foreground min-w-0 grow basis-60">Máy có thể báo nhầm. Sai thật thì xuất lại video.</p>
      </div>
    </section>
  );
}
