import { XIcon } from "@phosphor-icons/react";
import { cn } from "cn";
import { AnimatePresence, m } from "motion/react";
import { useState } from "react";
import { SPRING_GENTLE, StudioProgress } from "@/components/motion-primitives";
import { RestartDialog } from "@/components/restart-dialog";
import { Button } from "@/components/ui/button";
import type { Updates } from "@/hooks/use-updates";
import { cancelDownload } from "@/lib/api";

interface Props {
  updates: Updates;
  /** False where the same is already on the screen. */
  allowed: boolean;
  /** The sidebar shows only its icons. */
  narrow: boolean;
}

/** A small card beside the update button of the sidebar, when there is a new version of the app. */
export function UpdateNotice({ updates, allowed, narrow }: Props) {
  const { found, task, downloaded, appError } = updates;
  const [confirming, setConfirming] = useState(false);
  const shown = allowed && updates.noticeOpen ? found : null;
  const share = task?.kind === "app" ? task.share : null;

  return (
    <>
      <p role="status" className="sr-only">
        {shown && `Có Speech Bee ${shown.version}`}
      </p>
      <AnimatePresence>
        {shown && (
          <m.section
            aria-label="Bản mới của Speech Bee"
            initial={{ opacity: 0, x: -12 }}
            animate={{ opacity: 1, x: 0 }}
            exit={{ opacity: 0, x: -12 }}
            transition={SPRING_GENTLE}
            className={cn("bg-popover text-popover-foreground fixed bottom-5 z-40 w-80 transition-[left] duration-350 ease-glide rounded-2xl border p-4 shadow-xl", narrow ? "left-19" : "left-71")}
          >
            <div className="mb-2 flex items-start gap-2">
              <h2 className="mr-auto text-base">Có Speech Bee {shown.version}</h2>
              <Button variant="ghost" size="icon-sm" className="-mt-1 -mr-1" aria-label="Đóng thông báo" onClick={updates.closeNotice}>
                <XIcon />
              </Button>
            </div>
            {shown.notes && <p className="text-muted-foreground selectable mb-3 max-h-32 overflow-y-auto text-sm whitespace-pre-line">{shown.notes}</p>}
            {appError && (
              <p role="alert" className="text-destructive mb-3 text-sm">
                {appError}
              </p>
            )}

            {task?.kind === "ai" && <p className="text-muted-foreground mb-3 text-sm">Cập nhật được sau khi cài xong bộ đọc và mô hình.</p>}

            {task?.kind === "app" ? (
              <div className="flex items-end gap-3">
                <div className="flex-1">
                  <p className="mb-2 text-sm tabular-nums">{share === null ? "Đang tải bản mới…" : `Đang tải bản mới, ${Math.round(share * 100)}%`}</p>
                  <StudioProgress value={share} label="Đang tải bản mới" />
                </div>
                <Button variant="outline" onClick={() => void cancelDownload()}>
                  Hủy
                </Button>
              </div>
            ) : (
              <div className="flex gap-2">
                {downloaded ? (
                  <Button className="flex-1" disabled={task !== null} onClick={() => setConfirming(true)}>
                    {task?.kind === "restart" ? "Đang mở bộ cài…" : "Khởi động lại để cập nhật"}
                  </Button>
                ) : (
                  <Button className="flex-1" disabled={task !== null} onClick={() => void updates.download()}>
                    Cập nhật
                  </Button>
                )}
                <Button variant="outline" onClick={updates.closeNotice}>
                  Đóng
                </Button>
              </div>
            )}
          </m.section>
        )}
      </AnimatePresence>
      <RestartDialog open={confirming} onOpenChange={setConfirming} onRestart={() => void updates.restart()} />
    </>
  );
}
