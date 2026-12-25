import { CheckCircleIcon } from "@phosphor-icons/react";
import { useState } from "react";
import { TaskError } from "@/components/task-error";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Label } from "@/components/ui/label";
import type { Updates } from "@/hooks/use-updates";
import { type AiComponent, cancelDownload } from "@/lib/api";
import { fileSize } from "@/lib/format";

interface Props {
  updates: Updates;
  autoCheck: boolean;
  onAutoCheck: (on: boolean) => void;
}

export function UpdatesPanel({ updates, autoCheck, onAutoCheck }: Props) {
  const { components, found, task, lastCheck } = updates;
  const [confirming, setConfirming] = useState(false);
  const wrong = components?.filter((c) => c.state !== "ready") ?? [];
  const missing = wrong.some((c) => c.state === "missing");
  const downloadSize = fileSize(wrong.reduce((sum, c) => sum + c.downloadBytes, 0));

  return (
    <div className="h-full overflow-y-auto pb-7">
      <div className="max-w-2xl">
        <p className="text-muted-foreground mb-5">
          Speech Bee {updates.appVersion}
          {lastCheck > 0 && `, kiểm tra lần cuối ${new Date(lastCheck).toLocaleString("vi-VN", { dateStyle: "short", timeStyle: "short" })}`}
        </p>

        <div className="mb-6 flex items-center gap-5">
          <Button variant={updates.waiting ? "outline" : "default"} disabled={task !== null} onClick={() => void updates.check()}>
            {task?.kind === "check" ? "Đang kiểm tra…" : "Kiểm tra cập nhật"}
          </Button>
          <Label className="flex items-center gap-2.5">
            <Checkbox checked={autoCheck} onCheckedChange={(on) => onAutoCheck(on === true)} />
            Tự kiểm tra mỗi ngày
          </Label>
        </div>

        {updates.error && (
          <div className="mb-6">
            <TaskError message={updates.error} />
          </div>
        )}

        {found && (
          <section className="bg-accent text-accent-foreground mb-6 rounded-lg p-5">
            <h2 className="mb-2 text-lg">Có Speech Bee {found.version}</h2>
            {found.notes && <p className="selectable mb-4 max-h-48 overflow-y-auto whitespace-pre-line">{found.notes}</p>}
            {task?.kind === "app" ? (
              <Progress label="Đang tải bản mới" share={task.share} cancellable />
            ) : updates.downloaded ? (
              <Button disabled={task !== null} onClick={() => setConfirming(true)}>
                {task?.kind === "restart" ? "Đang mở bộ cài…" : "Khởi động lại để cập nhật"}
              </Button>
            ) : (
              <Button disabled={task !== null} onClick={() => void updates.download()}>
                Tải bản mới
              </Button>
            )}
          </section>
        )}
        {!found && lastCheck > 0 && components && wrong.length === 0 && task === null && !updates.error && (
          <p className="mb-6 flex items-center gap-2">
            <CheckCircleIcon weight="fill" className="text-ring size-5" /> Bạn đang dùng bản mới nhất.
          </p>
        )}

        <h2 className="mb-1 text-lg">Bộ đọc và mô hình</h2>
        <p className="text-muted-foreground mb-3 text-sm">Đây là những phiên bản đã được thử cùng Speech Bee {updates.appVersion}.</p>
        {components === null && <p className="text-muted-foreground">Đang kiểm tra tệp trên máy…</p>}
        <ul className="mb-4">
          {components?.map((component) => (
            <li key={component.id} className="flex items-baseline gap-4 border-b py-2.5 last:border-0">
              <span className="mr-auto min-w-0">{component.name}</span>
              <span className="text-muted-foreground selectable text-sm tabular-nums">{component.version}</span>
              <ComponentState component={component} />
            </li>
          ))}
        </ul>
        {task?.kind === "ai" ? (
          task.progress.stage === "download" ? (
            <Progress label="Đang tải" share={task.progress.share} cancellable />
          ) : (
            <Progress label="Đang thay và chạy thử" share={null} />
          )
        ) : (
          wrong.length > 0 && (
            <Button disabled={task !== null} onClick={() => void updates.installAi()}>
              {missing ? "Tải phần còn thiếu" : "Cập nhật bộ đọc và mô hình"} ({downloadSize})
            </Button>
          )
        )}

        <p className="text-muted-foreground mt-8 max-w-[65ch] text-sm">
          Khi kiểm tra và tải, ứng dụng kết nối tới GitHub và Hugging Face. Văn bản, âm thanh và giọng của bạn không được gửi đi.
        </p>
      </div>

      <AlertDialog open={confirming} onOpenChange={setConfirming}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Khởi động lại để cập nhật?</AlertDialogTitle>
            <AlertDialogDescription>
              Việc đang chạy sẽ dừng lại. Bản đọc và lời chép đã lưu, văn bản đang nhập và giọng của bạn vẫn còn.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>Để sau</AlertDialogCancel>
            <AlertDialogAction onClick={() => void updates.restart()}>Khởi động lại</AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  );
}

function ComponentState({ component: { state, downloadBytes } }: { component: AiComponent }) {
  if (state === "ready") return <span className="w-36 text-right text-sm">Sẵn sàng</span>;
  return (
    <span className="text-ring w-36 text-right text-sm font-medium">
      {state === "missing" ? "Chưa có" : "Cần cập nhật"}, {fileSize(downloadBytes)}
    </span>
  );
}

function Progress({ label, share, cancellable }: { label: string; share: number | null; cancellable?: boolean }) {
  return (
    <div className="flex items-center gap-4">
      <div className="flex-1">
        <p className="mb-2">{share === null ? `${label}…` : `${label}, ${Math.round(share * 100)}%`}</p>
        <progress
          aria-label={label}
          className="[&::-webkit-progress-bar]:bg-muted [&::-webkit-progress-value]:bg-primary h-2 w-full overflow-hidden rounded-full"
          value={share ?? undefined}
        />
      </div>
      {cancellable && (
        <Button variant="outline" onClick={() => void cancelDownload()}>
          Hủy
        </Button>
      )}
    </div>
  );
}
